mod image_reader;
use crate::image_reader::read_image;

fn main() {
    read_image("Hello!");
    println!("Hello, world!");
}
