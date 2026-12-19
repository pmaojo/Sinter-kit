//! Toolchain Android sin NDK, patrón de rackai `android/toolchain`:
//! stubs de Bionic para enlazar con clang+lld, y parche del
//! manifiesto binario que genera aapt1 (targetSdk + exported).

pub(super) const LINKER_SH: &str = r#"#!/usr/bin/env bash
# Enlazador de rustc para Android sin NDK: clang+lld, sin libc del host, con los stubs de Bionic
# de make-stubs.sh. Variables: ANDROID_TRIPLE (clang), ANDROID_STUBS (dir de stubs).
# Los símbolos sin resolver se difieren al cargador de Android (enlace perezoso, -z lazy).
exec clang --target="${ANDROID_TRIPLE:?}" -fuse-ld=lld -nostdlib -nostartfiles \
  -L"${ANDROID_STUBS:?}" -Wl,--unresolved-symbols=ignore-all -Wl,-z,max-page-size=16384 \
  "$@" -Wl,-z,lazy -Wl,--no-as-needed -lc -lm -ldl -llog
"#;

pub(super) const MAKE_STUBS_SH: &str = r#"#!/usr/bin/env bash
# Crea, para un triple Android dado, librerías compartidas vacías con el SONAME de las de Bionic
# (libc, libm, libdl, liblog) y un libunwind.a mínimo, de modo que se pueda enlazar sin el NDK.
# Los símbolos reales los resuelve el cargador dinámico de Android al hacer dlopen.
#   uso: make-stubs.sh <triple-clang> <dir-salida>     p. ej. aarch64-linux-android21 stubs/arm64-v8a
set -euo pipefail
triple="$1"; out="$2"; mkdir -p "$out"
here="$(cd "$(dirname "$0")" && pwd)"
for lib in c m dl log; do
  clang --target="$triple" -fuse-ld=lld -nostdlib -shared \
    -Wl,-soname,lib$lib.so -o "$out/lib$lib.so" -x c /dev/null
done
clang --target="$triple" -O2 -ffreestanding -fno-stack-protector -c \
  "$here/unwind_stubs.c" -o "$out/unwind_stubs.o"
rm -f "$out/libunwind.a"
llvm-ar rc "$out/libunwind.a" "$out/unwind_stubs.o"
rm -f "$out/unwind_stubs.o"
"#;

pub(super) const UNWIND_STUBS_C: &str = r#"/* Sustituto mínimo del desenrollador (libunwind del NDK) para compilar sin NDK. La librería se
 * construye con panic=abort, así que estas rutas no se ejecutan: std solo las referencia desde su
 * código de panic_unwind / backtrace. _Unwind_Backtrace devuelve _URC_END_OF_STACK (5). */
typedef unsigned long uptr;
int _Unwind_Backtrace(void *cb, void *arg) { (void)cb; (void)arg; return 5; }
uptr _Unwind_GetIP(void *ctx) { (void)ctx; return 0; }
uptr _Unwind_GetIPInfo(void *ctx, int *before) { (void)ctx; if (before) *before = 0; return 0; }
uptr _Unwind_GetLanguageSpecificData(void *ctx) { (void)ctx; return 0; }
uptr _Unwind_GetRegionStart(void *ctx) { (void)ctx; return 0; }
uptr _Unwind_GetDataRelBase(void *ctx) { (void)ctx; return 0; }
uptr _Unwind_GetTextRelBase(void *ctx) { (void)ctx; return 0; }
void _Unwind_SetGR(void *ctx, int i, uptr v) { (void)ctx; (void)i; (void)v; }
void _Unwind_SetIP(void *ctx, uptr v) { (void)ctx; (void)v; }
void _Unwind_Resume(void *exc) { (void)exc; __builtin_trap(); }
"#;

pub(super) const PATCH_MANIFEST_PY: &str = r#"#!/usr/bin/env python3
"""Parchea el AndroidManifest.xml binario (AXML) que genera aapt1 contra el android.jar API 23.

aapt1 no conoce atributos posteriores a API 23, pero Android moderno (y Play Protect) exige un
targetSdkVersion reciente y `android:exported` explícito. Este script, sobre el APK ya empaquetado:
  1. sube `targetSdkVersion` al valor pedido;
  2. añade `android:exported="true"` a las <activity> que lleven <intent-filter>.
Uso: patch_manifest.py <apk-entrada> <apk-salida> <targetSdk>
"""
import struct, sys, zipfile

RES_STRING_POOL, RES_XML_RESOURCE_MAP = 0x0001, 0x0180
RES_START_NS, RES_END_NS, RES_START_EL, RES_END_EL = 0x0100, 0x0101, 0x0102, 0x0103
ATTR_EXPORTED_ID = 0x01010010
ATTR_TARGET_SDK_ID = 0x01010270
TYPE_STRING, TYPE_INT_DEC, TYPE_BOOL = 0x03, 0x10, 0x12


def read_pool(b, off):
    typ, hsz, size, nstr, nsty, flags, sstart, ystart = struct.unpack_from('<HHIIIIII', b, off)
    assert typ == RES_STRING_POOL and nsty == 0 and not (flags & 0x100), 'solo UTF-16 sin estilos'
    offs = struct.unpack_from('<%dI' % nstr, b, off + hsz)
    out = []
    for o in offs:
        p = off + sstart + o
        n = struct.unpack_from('<H', b, p)[0]
        out.append(b[p + 2:p + 2 + 2 * n].decode('utf-16-le'))
    return out, size


def write_pool(strings):
    data, offs = b'', []
    for s in strings:
        offs.append(len(data))
        data += struct.pack('<H', len(s)) + s.encode('utf-16-le') + b'\0\0'
    data += b'\0' * (-len(data) % 4)
    hsz = 28
    sstart = hsz + 4 * len(strings)
    size = sstart + len(data)
    return struct.pack('<HHIIIIII', RES_STRING_POOL, hsz, size, len(strings), 0, 0, sstart, 0) \
        + struct.pack('<%dI' % len(strings), *offs) + data


def patch(manifest, target_sdk):
    b = manifest
    pool, psize = read_pool(b, 8)
    pos = 8 + psize
    typ, hsz, rsize = struct.unpack_from('<HHI', b, pos)
    assert typ == RES_XML_RESOURCE_MAP
    ids = list(struct.unpack_from('<%dI' % ((rsize - hsz) // 4), b, pos + hsz))
    pos += rsize
    n = len(ids)  # `exported` se inserta justo después de las cadenas con id de recurso
    pool.insert(n, 'exported')
    ids.insert(n, ATTR_EXPORTED_ID)
    sh = lambda i: i + 1 if i != 0xFFFFFFFF and i >= n else i  # reindexado de cadenas
    android_ns = None
    out = b''
    # Primero detectar qué <activity> llevan <intent-filter> (solo hace falta exported ahí).
    nodes = []
    while pos < len(b):
        typ, hsz, size = struct.unpack_from('<HHI', b, pos)
        nodes.append((typ, b[pos:pos + size]))
        pos += size
    names = lambda c: pool[sh(struct.unpack_from('<I', c, 20)[0])]
    # índice de elemento -> ¿tiene intent-filter hijo?
    has_filter, stack = {}, []
    for i, (typ, c) in enumerate(nodes):
        if typ == RES_START_EL:
            stack.append(i)
            if names(c) == 'intent-filter' and len(stack) >= 2:
                has_filter[stack[-2]] = True
        elif typ == RES_END_EL:
            stack.pop()
    for i, (typ, c) in enumerate(nodes):
        if typ in (RES_START_NS, RES_END_NS):
            h = c[:16]
            pre, uri = struct.unpack_from('<II', c, 16)
            if android_ns is None and pool[sh(uri)].endswith('android'):
                android_ns = sh(uri)
            c = h + struct.pack('<II', sh(pre), sh(uri))
        elif typ == RES_START_EL:
            h = c[:16]
            ns, name, astart, asize, acount, idat, cat, sat = struct.unpack_from('<IIHHHHHH', c, 16)
            attrs = []
            for k in range(acount):
                a = list(struct.unpack_from('<IIIHBBI', c, 36 + 20 * k))
                # a = ns, name, raw, size, res0, type, data
                a[0], a[1], a[2] = sh(a[0]), sh(a[1]), sh(a[2])
                if a[5] == TYPE_STRING:
                    a[6] = sh(a[6])
                nm = pool[a[1]]
                if nm == 'targetSdkVersion' and a[5] == TYPE_INT_DEC:
                    a[6] = target_sdk
                attrs.append(a)
            ename = pool[sh(name)]
            if ename == 'activity' and has_filter.get(i) and not any(pool[a[1]] == 'exported' for a in attrs):
                new = [android_ns if android_ns is not None else attrs[0][0], n, 0xFFFFFFFF, 8, 0, TYPE_BOOL, 0xFFFFFFFF]
                at = next((k for k, a in enumerate(attrs) if pool[a[1]] == 'name'), -1) + 1
                attrs.insert(at, new)
                idat, cat, sat = [(v + 1 if v and v > at else v) for v in (idat, cat, sat)]
            body = struct.pack('<IIHHHHHH', sh(ns), sh(name), astart, asize, len(attrs), idat, cat, sat)
            for a in attrs:
                body += struct.pack('<IIIHBBI', *a)
            c = struct.pack('<HHI', typ, 16, 16 + len(body)) + c[8:16] + body
        elif typ == RES_END_EL:
            h = c[:16]
            ns, name = struct.unpack_from('<II', c, 16)
            c = h + struct.pack('<II', sh(ns), sh(name))
        out += c
    rmap = struct.pack('<HHI', RES_XML_RESOURCE_MAP, 8, 8 + 4 * len(ids)) + struct.pack('<%dI' % len(ids), *ids)
    body = write_pool(pool) + rmap + out
    return struct.pack('<HHI', 0x0003, 8, 8 + len(body)) + body


def main():
    src, dst, sdk = sys.argv[1], sys.argv[2], int(sys.argv[3])
    with zipfile.ZipFile(src) as zi, zipfile.ZipFile(dst, 'w') as zo:
        for item in zi.infolist():
            data = zi.read(item.filename)
            if item.filename == 'AndroidManifest.xml':
                data = patch(data, sdk)
            zo.writestr(item, data, compress_type=item.compress_type)


if __name__ == '__main__':
    main()
"#;
