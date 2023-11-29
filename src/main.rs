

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

    let data: [f32; 36] = [
                    
    -1.0, -1.0, 0.5, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0,
    -1.0, 1.0, 0.5, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0,
    1.0, -1.0, 0.5, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0,
    1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0,
    
    ];


    unsafe{

        render::gl::GenVertexArrays(4,vao.as_mut_ptr());
        render::gl::BindVertexArray(vao[0]);
        assert_ne!(vao, [0,0,0,0]);
        
        vbo = render::init_vbo_array();
        assert_ne!(vbo, [0,0,0,0]);
        render::gl::BufferData(render::gl::ARRAY_BUFFER, std::mem::size_of_val(&data) as isize, data.as_ptr().cast(), render::gl::DYNAMIC_DRAW);

        render::init_tex_vertattribs();

        

        let vertex_shader_source = render::load_shader("vertex".to_owned());
        let fragment_shader_source = render::load_shader("fragment".to_owned());
        let geometry_shader_source = render::load_shader("geometry".to_owned());

        shader_program = render::create_shader_program(vertex_shader_source, fragment_shader_source, geometry_shader_source);
        render::gl::UseProgram(shader_program);
        
        let mut tex: u32 = 0;
        render::gl::GenTextures(1, &mut tex);
        render::gl::BindTexture(render::gl::TEXTURE_2D, tex);

        // set the texture wrapping/filtering options (on the currently bound texture object)
        render::gl::TexParameteri(render::gl::TEXTURE_2D, render::gl::TEXTURE_WRAP_S, render::gl::REPEAT as i32);	
        render::gl::TexParameteri(render::gl::TEXTURE_2D, render::gl::TEXTURE_WRAP_T, render::gl::REPEAT as i32);
        render::gl::TexParameteri(render::gl::TEXTURE_2D, render::gl::TEXTURE_MIN_FILTER, render::gl::LINEAR_MIPMAP_LINEAR as i32);
        render::gl::TexParameteri(render::gl::TEXTURE_2D, render::gl::TEXTURE_MAG_FILTER, render::gl::LINEAR as i32);


        let mut image = texture::load_image_to_buffer("src/assets/floor_stone_1.png".to_owned());
        image = image.flipv();
        let image = image.to_rgba32f();
        let pixels = image.to_vec();

        render::gl::TexImage2D(render::gl::TEXTURE_2D,
            0,
            render::gl::RGBA as i32,
            image.width() as i32,
            image.height() as i32,
            0,
            render::gl::RGBA,
            render::gl::FLOAT,
            pixels.as_ptr() as *const _
        );

        render::gl::GenerateMipmap(render::gl::TEXTURE_2D);


        

        render::gl::Enable(gl::DEPTH_TEST);
        println!("{} {}","Gl Error Code:".italic().green(),render::gl::GetError());
        
        

    }

    // Use a texture

    
    

    
    println!("{}","Starting Gameloop...".green().italic());
    'gameloop: loop {
  
        for event in event_pump.poll_iter() {

            match event {

                sdl2::event::Event::Quit { .. } => break 'gameloop,
                _ => {}                
            }
        }

        







        unsafe { 

            render::gl::ClearColor(0.05, 0.4, 0.5, 1.0);
            render::gl::Clear(gl::DEPTH_BUFFER_BIT);
            render::gl::Clear(gl::COLOR_BUFFER_BIT);
            
            render::gl::DrawArrays(gl::TRIANGLE_STRIP, 0, (data.len()/9) as i32);   

            window.gl_swap_window(); 
        }
        


    }



}
