use image::{imageops::blur, ImageBuffer, Rgba, RgbaImage};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "image_processor")]
#[command(about = "Sample project presenting blur differences betwen two image crates versions")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a sample image
    Generate {
        /// Output filename for the generated image
        #[arg(short= 'o', long)]
        output: String,
    },
    /// Compare two images pixel by pixel
    Compare {
        /// Path to the first image
        #[arg(short = '1', long)]
        image1: String,
        /// Path to the second image
        #[arg(short = '2', long)]
        image2: String,
    },
}

fn create_and_process_image(output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // 2.1) Create empty 100x100 image and fill it with white pixels
    let mut image: RgbaImage = ImageBuffer::new(20, 20);
    
    // 2.2) Add black pixels using the specified loop
    for x in 0..4 {
        for y in 0..1 {
            image.put_pixel(x, y, Rgba([255, 255, 255, 255])); // Black with full opacity
        }
    }
    
    // 2.3) Apply blur effect
    let blurred_image = blur(&image, 2.3);
    
    // 2.4) Save the image to file
    blurred_image.save(output_path)?;
 
    Ok(())
}

fn compare_pixels(image1: &RgbaImage, image2: &RgbaImage) {
    let (width1, height1) = image1.dimensions();
    let (width2, height2) = image2.dimensions();
    
    // Check if images have the same dimensions
    if width1 != width2 || height1 != height2 {
        println!("Images have different dimensions:");
        println!("Image 1: {}x{}", width1, height1);
        println!("Image 2: {}x{}", width2, height2);
        return;
    }
    
    let mut differences_found = 0;
    
    // Compare each pixel
    for y in 0..height1 {
        for x in 0..width1 {
            let pixel1 = image1.get_pixel(x, y);
            let pixel2 = image2.get_pixel(x, y);
            
            // Compare RGBA values
            if pixel1 != pixel2 {
                differences_found += 1;
                println!("Pixel difference at ({}, {}):", x, y);
                println!("  Image 1: R:{}, G:{}, B:{}, A:{}", 
                    pixel1[0], pixel1[1], pixel1[2], pixel1[3]);
                println!("  Image 2: R:{}, G:{}, B:{}, A:{}", 
                    pixel2[0], pixel2[1], pixel2[2], pixel2[3]);
                println!();
            }
        }
    }
    
    if differences_found == 0 {
        println!("No pixel differences found between the two images.");
    } else {
        println!("Total differences found: {}", differences_found);
    }
}

fn load_image(path: &str) -> Result<RgbaImage, Box<dyn std::error::Error>> {
    let img = image::open(path)?;
    Ok(img.to_rgba8())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Generate { output } => {
            println!("Generating sample image...");
            create_and_process_image(&output)?;
            println!("Sample image saved as '{}'", output);
        }
        Commands::Compare { image1, image2 } => {
            println!("Comparing images: {} and {}", image1, image2);
            let img1 = load_image(&image1)?;
            let img2 = load_image(&image2)?;
            compare_pixels(&img1, &img2);
        }
    }

    Ok(())
}
