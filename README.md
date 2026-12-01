# Easily optimize images using Rust

[![Latest version on crates.io](https://img.shields.io/crates/v/spatie-image-optimizer.svg?style=flat-square)](https://crates.io/crates/spatie-image-optimizer)
[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/image-optimizer-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/image-optimizer-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/image-optimizer-rust/blob/main/LICENSE.md)
[![Total downloads](https://img.shields.io/crates/d/spatie-image-optimizer.svg?style=flat-square)](https://crates.io/crates/spatie-image-optimizer)

Optimize PNG, JPG, WebP, AVIF, SVG and GIF files by running them through a chain of image optimization tools.

```rust,no_run
# fn main() -> Result<(), spatie_image_optimizer::Error> {
# let directory = tempfile::tempdir()?;
# let source = directory.path().join("image.jpg");
# std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/image.jpg"), &source)?;
# let path_to_image = source.as_path();
use spatie_image_optimizer::OptimizerChainFactory;

let optimizer_chain = OptimizerChainFactory::create();

optimizer_chain.optimize(path_to_image)?;
# assert_eq!(spatie_image_optimizer::Image::new(&source)?.mime()?, "image/jpeg");
# Ok(())
# }
```

## Support us

[<img src="https://spatie.be/github-ad-image/image-optimizer-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/image-optimizer-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/image-optimizer-rust/v2/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-image-optimizer
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

Original PHP package by Freek Van der Herten and [contributors](https://github.com/spatie/image-optimizer/graphs/contributors).
Test images are copied from the PHP package; the photo is by Jeff Sheldon via Unsplash.

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/image-optimizer-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
