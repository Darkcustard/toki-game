use image::{io::Reader as ImageReader};



fn load_image_buffer() -> image::ImageBuffer<image::Rgba<u16>, Vec<u16>> {

    let image: image::ImageBuffer<image::Rgba<u16>, Vec<u16>> = ImageReader::open("src/assets/floor_stone_1.png").unwrap().decode()
        .unwrap()
        .as_rgba16()
        .unwrap()
        .to_owned();

    image
}