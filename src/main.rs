

// Libs
use colored::Colorize;


// Locals
mod render;
mod texture;
//mod perlin_2d;



fn main() {

    println!("\n\n{}\n","Starting Toki".bright_cyan().underline());

    println!("{}","Starting SDL context and video subsys...".green().italic());
    let sdl_context = render::sdl2::init().unwrap();
    let video_subsys = sdl_context.video().unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();

    println!("{}","Creating window...".green().italic());
    let window = render::create_window(sdl_context, &video_subsys, "Toki", [500,500]);
    let gl_context = window.gl_create_context().unwrap();

    println!("{}", "Loading GL...".green().italic());
    render::gl::load_with(|s| video_subsys.gl_get_proc_address(s) as *const std::os::raw::c_void);

    let mut vao: [u32;4] = [0,0,0,0];
    let mut vbo: [u32;4] = [0,0,0,0];
    let mut shader_program : u32 = 0;

    println!("{}","Building Shaders...".green().italic());

    unsafe{

        vao = render::init_vao_array();
        vbo = render::init_vbo_array();
        let vertex_shader_source = render::load_shader("vertex".to_owned());
        let fragment_shader_source = render::load_shader("fragment".to_owned());
        let geometry_shader_source = render::load_shader("geometry".to_owned());

        shader_program = render::create_shader_program(vertex_shader_source, fragment_shader_source, geometry_shader_source);

    }

    
    
    

    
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
