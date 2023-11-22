pub use gl;
pub use sdl2::{self, video::Window, Sdl, VideoSubsystem};
use colored::Colorize;



pub fn create_window( sdl_context: Sdl, video_subsys : VideoSubsystem, title: &str, resolution : [u32;2]) -> Window {

    let window = video_subsys.window(title, resolution[0], resolution[1])
        .position_centered()
        //.fullscreen()
        .opengl()
        .build()
        .expect("Failed To Create Window");  

    window 

}