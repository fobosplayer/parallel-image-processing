use image::{GenericImageView, ImageBuffer, Luma};

pub fn read_image(filename: &str) -> ImageBuffer<Luma<u8>, Vec<u8>> {
// 1. Open and decode the file in one go
    let img = image::open(filename)
        .expect("Check if file exists and is a valid image");

    // 2. Access properties
    let (width, height) = img.dimensions();
    println!("Image dimensions: {}x{}", width, height);

    // 3. Convert to grayscale (common for OCT)
    let gray_img = img.to_luma8();

	return gray_img;
}
