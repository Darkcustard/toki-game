

// Libs
use colored::Colorize;


// Locals
mod render;
//mod perlin_2d;



fn main() {

    println!("\n\n{}\n","Starting Toki".bright_cyan().underline());

    println!("{}","Starting SDL context and video subsys...".green().italic());
    let sdl_context = render::sdl2::init().unwrap();
    let video_subsys = sdl_context.video().unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();

    println!("{}","Creating window...".green().italic());
    let window = render::create_window(sdl_context, video_subsys, "Toki", [500,500]);

    
    println!("{}","Starting Gameloop...".green().italic());
    'gameloop: loop {
  
        for event in event_pump.poll_iter() {

            match event {

                sdl2::event::Event::Quit { .. } => break 'gameloop,
                _ => {}                
            }
        }
    }



}
