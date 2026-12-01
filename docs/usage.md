---
title: Usage
weight: 5
---

This is the default way to use the package:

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

- The chain checks the file contents and runs only tools that support its format.
- Matching tools overwrite the input. Output can grow or remain partial after a failure.
- Install the [optimization tools](installation-and-setup.md#optimization-tools) first. Missing binaries are logged failures, not skips.
- Enable `safe_output(true)` to publish only smaller, error-free output.

To keep the original image, you can pass through a second argument to `optimize_to`:

```rust,no_run
# fn main() -> Result<(), spatie_image_optimizer::Error> {
# let directory = tempfile::tempdir()?;
# let source = directory.path().join("image.jpg");
# let output = directory.path().join("optimized.jpg");
# std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/image.jpg"), &source)?;
# let path_to_image = source.as_path();
# let path_to_output = output.as_path();
use spatie_image_optimizer::OptimizerChainFactory;

let optimizer_chain = OptimizerChainFactory::create();

optimizer_chain.optimize_to(path_to_image, path_to_output)?;
# assert_eq!(spatie_image_optimizer::Image::new(&output)?.mime()?, "image/jpeg");
# assert_eq!(std::fs::read(&source)?, std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/image.jpg"))?);
# Ok(())
# }
```

In that example the package won't touch `path_to_image` and write an optimized version to `path_to_output`.

For guarantees about replacing the original, see [keeping the original safe](#keeping-the-original-safe).

<a id="setting-a-timeout"></a>

## Setting a timeout

Set each optimizer's time budget with `set_timeout(Duration)`:

```rust,no_run
# fn main() -> Result<(), spatie_image_optimizer::Error> {
# let directory = tempfile::tempdir()?;
# let source = directory.path().join("image.jpg");
# std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/image.jpg"), &source)?;
# let path_to_image = source.as_path();
# let optimizer_chain = spatie_image_optimizer::OptimizerChainFactory::create();
use std::time::Duration;

optimizer_chain
    .set_timeout(Duration::from_secs(10))
    .optimize(path_to_image)?;
# Ok(())
# }
```

In this example each optimizer in the chain will get a maximum 10 seconds to do its job.

<a id="handling-errors"></a>

## Handling errors

By default, when an optimizer fails (for example its binary exits with a non-zero status), the failure is logged and the chain simply continues with the next optimizer. If you'd rather be notified, or abort the whole chain, use `throws`.

Call `throws(true)` to make the chain return the failure and stop:

```rust,no_run
# fn main() -> Result<(), spatie_image_optimizer::Error> {
# let directory = tempfile::tempdir()?;
# let source = directory.path().join("image.jpg");
# std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/image.jpg"), &source)?;
# let path_to_image = source.as_path();
# let optimizer_chain = spatie_image_optimizer::OptimizerChainFactory::create();
optimizer_chain
    .throws(true)
    .optimize(path_to_image)?;
# Ok(())
# }
```

Pass `false` to keep the default "log and continue" behaviour explicitly:

```rust,no_run
# fn main() -> Result<(), spatie_image_optimizer::Error> {
# let directory = tempfile::tempdir()?;
# let source = directory.path().join("image.jpg");
# std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/image.jpg"), &source)?;
# let path_to_image = source.as_path();
# let optimizer_chain = spatie_image_optimizer::OptimizerChainFactory::create();
optimizer_chain
    .throws(false)
    .optimize(path_to_image)?;
# Ok(())
# }
```

Or pass a closure to decide for yourself. The handler receives the error, the optimizer that failed and the image being optimized. Return `Ok(())` to continue with the next optimizer, or return `Err(...)` to abort the chain:

```rust,no_run
# fn main() -> Result<(), spatie_image_optimizer::Error> {
# let directory = tempfile::tempdir()?;
# let source = directory.path().join("image.jpg");
# std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/image.jpg"), &source)?;
# let path_to_image = source.as_path();
# let optimizer_chain = spatie_image_optimizer::OptimizerChainFactory::create();
# fn report(error: &spatie_image_optimizer::Error) { eprintln!("{error}"); }
optimizer_chain
    .on_error(|exception, optimizer, image| {
        report(exception);

        // Return Ok(()) to continue the chain, or Err(...) to abort it.
        Ok(())
    })
    .optimize(path_to_image)?;
# Ok(())
# }
```

Any error raised while applying an optimizer, most notably a process timeout when an optimizer exceeds its [timeout](#setting-a-timeout), flows through this same mechanism. With the default (or `throws(false)`) it is caught and the chain continues; with `throws(true)` or a closure you get to inspect and decide what to do with it.

Validation and filesystem errors still return `Err`. Calling `throws` replaces a custom handler. A timeout returns `Error::Timeout`; `Error::Process` includes the exit code, stdout and stderr. Rust panics are not caught. `report` above is your application's error-reporting function.

## Creating your own optimization chains

If you want to customize the chain of optimizers you can do so by adding `Optimizer`s manually to an `OptimizerChain`.

Here's an example where we only want `jpegoptim` and `pngquant` to be used:

```rust
# fn main() -> Result<(), spatie_image_optimizer::Error> {
use spatie_image_optimizer::{OptimizerChain, Tool};

let optimizer_chain = OptimizerChain::new()
    .add_optimizer(Tool::Jpegoptim.with_options(["--strip-all", "--all-progressive"]))
    .add_optimizer(Tool::Pngquant.with_options(["--force"]));
# Ok(())
# }
```

Notice that you can pass the options an optimizer should use to `with_options`.

Inspect configured optimizers without exposing their storage:

```rust
# fn main() -> Result<(), spatie_image_optimizer::Error> {
use spatie_image_optimizer::{OptimizerChain, Tool};

let chain = OptimizerChain::new()
    .add_optimizer(Tool::Optipng.with_options(["-o2"]))
    .add_optimizer(Tool::Gifsicle.with_options(["-O3"]));

let names: Vec<_> = chain.get_optimizers().map(|optimizer| optimizer.name()).collect();
assert_eq!(names, ["optipng", "gifsicle"]);
# Ok(())
# }
```

`set_optimizers(Vec<Box<dyn Optimizer>>)` replaces all entries, retaining their order. Boxing is only needed when supplying a collection of different optimizer types; `add_optimizer` accepts an optimizer directly.

## Writing custom optimizers

Implement `Optimizer` for a command-line tool or application-specific operation:

```rust,no_run
# fn main() -> Result<(), spatie_image_optimizer::Error> {
use spatie_image_optimizer::{Error, Image, Logger, Optimizer, OptimizerChain, run_command};
use std::process::Command;
use std::time::Duration;

struct StripJpegMetadata;

impl Optimizer for StripJpegMetadata {
    fn name(&self) -> &str {
        "strip-jpeg-metadata"
    }

    fn can_handle(&self, image: &Image) -> bool {
        image.mime().is_ok_and(|mime| mime == "image/jpeg")
    }

    fn optimize(&self, image: &Image, logger: &dyn Logger, timeout: Duration) -> Result<(), Error> {
        let mut command = Command::new("jpegoptim");
        command.arg("--strip-all").arg(std::path::absolute(image.path())?);
        run_command(&mut command, timeout, logger)
    }
}
# let directory = tempfile::tempdir()?;
# let source = directory.path().join("image.jpg");
# std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/image.jpg"), &source)?;
OptimizerChain::new()
    .add_optimizer(StripJpegMetadata)
    .throws(true)
    .optimize(&source)?;
# assert!(std::fs::metadata(&source)?.len() < std::fs::metadata(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/image.jpg"))?.len());
# Ok(())
# }
```

- Use the same trait for an optimizer that calls a service. Write the result to `image.path()` and set your client's timeout from the supplied duration.
- Return errors, not panics. [`throws`](#handling-errors) and `on_error` apply to custom optimizers too.
- Own scratch files with RAII so cleanup finishes before error callbacks run.
- Commands use literal arguments, not a shell. Pass `["-q", "85"]`, not `["-q 85"]`.
- `set_options` replaces arguments, `set_binary_path` selects their directory, `set_binary_name` overrides an executable and `set_decode_binary_name` overrides the AVIF decoder.
- Zero disables binary timeouts. A timed-out direct child is killed and reaped; independently spawned descendants are not.

<a id="keeping-the-original-safe"></a>

## Keeping the original safe

Direct writes can leave partial or larger files. Use `safe_output(true)` for safer replacement; read the [examples and safety contract](safe-output-and-reports.md#keeping-the-original-safe). This is not a sandbox or an image-validity check.

<a id="reading-optimization-reports"></a>

## Reading optimization reports

Use `optimize_with_report` or `optimize_to_with_report` for sizes, timing and per-optimizer outcomes. See the [report example and field reference](safe-output-and-reports.md#reading-optimization-reports); check `report.status` before assuming a file was published.
