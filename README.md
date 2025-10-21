# blur_sample
Minimal reproducible example of changes in `blur` method behavior between image v0.25.5 and v0.25.8.

## Introduction

During the work on my company's project, we found that updating the [image](https://crates.io/crates/image) crate to 0.25.8 introduced changes in the [blur](https://docs.rs/image/0.25.8/image/imageops/fn.blur.html) method behavior. Differences are subtle, but we still have issues with them, as the logic we use works on a pixel level. As the project is closed-source, and I'm under NDA obligations, this repo is a minimal reproducible example presenting discovered differences. 

## How to use

There is a simple Clap CLI.

```
Usage: image_processor <COMMAND>

Commands:
  generate  Generate a sample image
  compare   Compare two images pixel by pixel
  help      Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```
Example of steps to make `blur` method comparison:

* Set image crate version to 0.25.5. Pay attention to use `image = "=0.25.5"` to pin the version.
* Execute `cargo run generate -o output_old.png`
* Set image crate version to 0.25.8
* Execute `cargo run generate -o output_new.png`
* Compare images. Command example: `cargo run compare -1 output.png -2 output1.png`

If images are identical, comparison should output: `No pixel differences found between the two images.` Otherwise, you will get a list of differences.
Output example:
```
Comparing images: output_old.png and output_new.png
Pixel difference at (0, 0):
  Image 1: R:69, G:69, B:69, A:69
  Image 2: R:141, G:141, B:141, A:141

Pixel difference at (1, 0):
  Image 1: R:63, G:63, B:63, A:63
  Image 2: R:129, G:129, B:129, A:129
...
Pixel difference at (4, 6):
  Image 1: R:0, G:0, B:0, A:0
  Image 2: R:1, G:1, B:1, A:1

Total differences found: 53
```
