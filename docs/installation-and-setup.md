---
title: Installation
weight: 3
---

You can install the package via Cargo. Add the crate to your `Cargo.toml`:

```toml
[dependencies]
spatie-image-optimizer = "1.0.3"
```

Requires Rust 1.89 or newer.

## Upgrading from 1.0.2

Optimizer failures retain an `Error` in `OptimizerStatus::Failed` instead of a string. Match the error variant to handle a particular failure, or call `to_string()` for display text. `OptimizerStatus` no longer implements `Clone`, `PartialEq` or `Eq`.

`get_optimizers()` returns an exact-size iterator of borrowed optimizers. Iterate it directly without `.iter()`, or use `.nth(index)` in place of slice indexing. Optimizer traits, binary configuration and custom error handlers keep their existing signatures.

<a id="optimization-tools"></a>

## Optimization tools

The package uses these optimizers for matching image formats:

- [Jpegoptim](https://github.com/tjko/jpegoptim)
- [Optipng](https://optipng.sourceforge.net/)
- [Pngquant](https://pngquant.org/)
- [SVGO](https://github.com/svg/svgo)
- [Gifsicle](https://www.lcdf.org/gifsicle/)
- [cwebp](https://developers.google.com/speed/webp/docs/precompiled)
- [avifdec and avifenc](https://github.com/AOMediaCodec/libavif)

Here's how to install all the optimizers on Ubuntu/Debian:

```sh
sudo apt-get install jpegoptim optipng pngquant gifsicle webp libavif-bin
npm install -g svgo@3
```

And here's how to install the binaries on MacOS (using [Homebrew](https://brew.sh/)):

```sh
brew install jpegoptim optipng pngquant gifsicle webp libavif
npm install -g svgo@3
```

And here's how to install the binaries on Fedora/RHEL/CentOS:

```sh
sudo dnf install jpegoptim optipng pngquant gifsicle libwebp-tools libavif-tools
npm install -g svgo@3
```

AVIF needs both `avifdec` and `avifenc` from libavif 0.9.3 or newer. Node is required for SVGO, not the library itself. On Windows, install the native executables and add them to `PATH`, or set their directory with `set_binary_path`. Missing binaries are optimizer failures, not silent skips. Installed tool versions affect supported flags and encoded output.
