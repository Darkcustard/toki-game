use image::{io::Reader as ImageReader, DynamicImage};



pub fn load_image_to_buffer( path : String ) -> DynamicImage {

    let img = ImageReader::open(path).unwrap().decode().unwrap();
    img
}