use crate::conv::{film_active, usize_at, Activation, Conv, Cursor};
use crate::error::{NamError, Result};
use serde_json::Value;

struct Layer {
    conv: Conv,
    mixin: Vec<f32>,
    layer1x1: Option<(Vec<f32>, Vec<f32>)>,
    head1x1: Option<(Vec<f32>, Vec<f32>, usize)>,
    activation: Activation,
    gated: bool,
}

struct LayerArray {
    rechannel: Vec<f32>,
    in_ch: usize,
    channels: usize,
    bottleneck: usize,
    layers: Vec<Layer>,
    head: Conv,
}

pub struct WaveNet {
    arrays: Vec<LayerArray>,
    head_scale: f32,
    cur: Vec<f32>,
    next: Vec<f32>,
    z: Vec<f32>,
    head_accum: Vec<f32>,
    head_out: Vec<f32>,
}

impl WaveNet {
    pub fn parse(config: &Value, weights: &[f32]) -> Result<Self> {
        if config.get("head").is_some_and(|h| !h.is_null()) {
            return Err(NamError::Unsupported("post-stack head".into()));
        }
        let head_scale = config
            .get("head_scale")
            .and_then(Value::as_f64)
            .ok_or_else(|| NamError::Invalid("falta head_scale".into()))?
            as f32;
        let layer_cfgs = config
            .get("layers")
            .and_then(Value::as_array)
            .ok_or_else(|| NamError::Invalid("faltan layers".into()))?;
        let mut cur = Cursor::new(weights);
        let mut arrays = Vec::new();
        let mut max_ch = 1usize;
        for lc in layer_cfgs {
            arrays.push(Self::parse_array(lc, &mut cur, &mut max_ch)?);
        }
        // El último peso repite head_scale en el formato .nam.
        let tail = cur.take(cur.remaining())?;
        if tail.len() > 1 || (tail.len() == 1 && (tail[0] - head_scale).abs() > 1e-6) {
            return Err(NamError::Invalid(format!(
                "sobran {} pesos tras la red",
                tail.len()
            )));
        }
        Ok(Self {
            arrays,
            head_scale,
            cur: vec![0.0; 256 * max_ch],
            next: vec![0.0; 256 * max_ch],
            z: vec![0.0; 256 * 2 * max_ch],
            head_accum: vec![0.0; 256 * max_ch],
            head_out: vec![0.0; 256 * max_ch],
        })
    }

    fn parse_array(lc: &Value, cur: &mut Cursor, max_ch: &mut usize) -> Result<LayerArray> {
        let in_ch = usize_at(lc, "input_size")?;
        let cond = usize_at(lc, "condition_size")?;
        let channels = usize_at(lc, "channels")?;
        let bottleneck = lc
            .get("bottleneck")
            .and_then(Value::as_u64)
            .map_or(channels, |n| n as usize);
        if cond != 1 {
            return Err(NamError::Unsupported(format!("condition_size {cond}")));
        }
        for key in ["groups_input", "groups_input_mixin"] {
            if lc.get(key).and_then(Value::as_u64).unwrap_or(1) != 1 {
                return Err(NamError::Unsupported(format!("{key} != 1")));
            }
        }
        for key in [
            "conv_pre_film",
            "conv_post_film",
            "input_mixin_pre_film",
            "input_mixin_post_film",
            "activation_pre_film",
            "activation_post_film",
            "layer1x1_post_film",
            "head1x1_post_film",
        ] {
            if lc.get(key).is_some_and(film_active) {
                return Err(NamError::Unsupported(format!("FiLM {key}")));
            }
        }
        let kernels: Vec<usize> = lc["kernel_sizes"]
            .as_array()
            .ok_or_else(|| NamError::Invalid("faltan kernel_sizes".into()))?
            .iter()
            .filter_map(Value::as_u64)
            .map(|n| n as usize)
            .collect();
        let dilations: Vec<usize> = lc["dilations"]
            .as_array()
            .ok_or_else(|| NamError::Invalid("faltan dilations".into()))?
            .iter()
            .filter_map(Value::as_u64)
            .map(|n| n as usize)
            .collect();
        let acts = lc["activation"]
            .as_array()
            .ok_or_else(|| NamError::Invalid("falta activation".into()))?;
        let gating = lc.get("gating_mode").and_then(Value::as_array);
        let layer1x1_active = lc
            .get("layer1x1")
            .is_some_and(|v| v.get("active").and_then(Value::as_bool).unwrap_or(false));
        let head1x1 = lc
            .get("head1x1")
            .filter(|v| v.get("active").and_then(Value::as_bool).unwrap_or(false));
        let rechannel = cur.take(channels * in_ch)?;
        let mut layers = Vec::new();
        for (i, (&kernel, &dilation)) in kernels.iter().zip(&dilations).enumerate() {
            let mode = gating
                .and_then(|g| g.get(i))
                .and_then(Value::as_str)
                .unwrap_or("none");
            let gated = match mode {
                "none" => false,
                "gated" => true,
                other => return Err(NamError::Unsupported(format!("gating {other}"))),
            };
            let conv_out = if gated { 2 * bottleneck } else { bottleneck };
            let conv = Conv::new(channels, conv_out, kernel, dilation, true, cur)?;
            let mixin = cur.take(conv_out * cond)?;
            let layer1x1 = if layer1x1_active {
                Some((cur.take(channels * bottleneck)?, cur.take(channels)?))
            } else {
                None
            };
            let head1x1 = match head1x1 {
                Some(h) => {
                    let out = usize_at(h, "out_channels")?;
                    Some((cur.take(out * bottleneck)?, cur.take(out)?, out))
                }
                None => None,
            };
            layers.push(Layer {
                conv,
                mixin,
                layer1x1,
                head1x1,
                activation: Activation::parse(&acts[i.min(acts.len() - 1)])?,
                gated,
            });
        }
        let head_cfg = lc
            .get("head")
            .ok_or_else(|| NamError::Invalid("falta head de layer array".into()))?;
        let head_in = head1x1
            .map(|h| usize_at(h, "out_channels"))
            .transpose()?
            .unwrap_or(bottleneck);
        let head = Conv::new(
            head_in,
            usize_at(head_cfg, "out_channels")?,
            usize_at(head_cfg, "kernel_size")?,
            1,
            head_cfg
                .get("bias")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            cur,
        )?;
        *max_ch = (*max_ch).max(channels).max(bottleneck).max(head_in);
        Ok(LayerArray {
            rechannel,
            in_ch,
            channels,
            bottleneck,
            layers,
            head,
        })
    }

    pub fn reset(&mut self) {
        for array in &mut self.arrays {
            for layer in &mut array.layers {
                layer.conv.reset();
            }
            array.head.reset();
        }
    }

    pub fn receptive_field(&self) -> usize {
        self.arrays
            .iter()
            .flat_map(|a| {
                a.layers
                    .iter()
                    .map(|l| l.conv.dilation * (l.conv.kernel - 1))
            })
            .sum::<usize>()
            + self.arrays.iter().map(|a| a.head.kernel - 1).sum::<usize>()
    }

    pub fn process_block(&mut self, input: &[f32], out: &mut [f32]) {
        for (inp, outp) in input.chunks(256).zip(out.chunks_mut(256)) {
            self.process_chunk(inp, outp);
        }
    }

    fn process_chunk(&mut self, input: &[f32], out: &mut [f32]) {
        let frames = input.len();
        // cur = entrada mono como bloque de 1 canal.
        self.cur[..frames].copy_from_slice(input);
        let mut cur_len = 1usize;
        for array in &mut self.arrays {
            for f in 0..frames {
                for o in 0..array.channels {
                    self.next[f * array.channels + o] = (0..array.in_ch)
                        .map(|i| array.rechannel[o * array.in_ch + i] * self.cur[f * cur_len + i])
                        .sum();
                }
            }
            std::mem::swap(&mut self.cur, &mut self.next);
            cur_len = array.channels;
            self.head_accum[..frames * array.head.in_ch].fill(0.0);
            for layer in &mut array.layers {
                let conv_out = layer.conv.out_ch;
                layer.conv.process_block(
                    &self.cur[..frames * cur_len],
                    frames,
                    &mut self.z[..frames * conv_out],
                );
                let b = array.bottleneck;
                for f in 0..frames {
                    for o in 0..conv_out {
                        self.z[f * conv_out + o] += layer.mixin[o] * input[f];
                    }
                    for o in 0..b {
                        let v = self.z[f * conv_out + o];
                        self.z[f * conv_out + o] = if layer.gated {
                            layer.activation.apply(v)
                                * (1.0 / (1.0 + (-self.z[f * conv_out + o + b]).exp()))
                        } else {
                            layer.activation.apply(v)
                        };
                    }
                    match &layer.head1x1 {
                        Some((w, bias, out_ch)) => {
                            for o in 0..*out_ch {
                                self.head_accum[f * array.head.in_ch + o] += bias[o]
                                    + (0..b)
                                        .map(|i| w[o * b + i] * self.z[f * conv_out + i])
                                        .sum::<f32>();
                            }
                        }
                        None => {
                            for o in 0..b {
                                self.head_accum[f * array.head.in_ch + o] +=
                                    self.z[f * conv_out + o];
                            }
                        }
                    }
                    if let Some((w, bias)) = &layer.layer1x1 {
                        for o in 0..array.channels {
                            self.next[f * array.channels + o] = self.cur[f * cur_len + o]
                                + bias[o]
                                + (0..b)
                                    .map(|i| w[o * b + i] * self.z[f * conv_out + i])
                                    .sum::<f32>();
                        }
                    } else {
                        self.next[f * array.channels..(f + 1) * array.channels]
                            .copy_from_slice(&self.cur[f * cur_len..f * cur_len + array.channels]);
                    }
                }
                std::mem::swap(&mut self.cur, &mut self.next);
            }
            let head_in = array.head.in_ch;
            let head_out = array.head.out_ch;
            array.head.process_block(
                &self.head_accum[..frames * head_in],
                frames,
                &mut self.head_out[..frames * head_out],
            );
            for f in 0..frames {
                out[f] = self.head_out[f * head_out] * self.head_scale;
            }
        }
    }
}
