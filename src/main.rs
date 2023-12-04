

// Libs
use colored::Colorize;

// Locals
mod render;
mod object;
mod utility;


//mod perlin_2d;



fn main() {

    println!("\n\n{}\n","Starting Toki".bright_cyan().underline());

    let resolution: [u32;2] = [500,500];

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

    let mut texture_ids = Vec::new();

    let mut tiles: Vec<object::DefaultTile> = Vec::new();

    let x_count = 10;
    let y_count = 10;
    let width = resolution[0] as i32 / x_count;
    let height = resolution[1] as i32 / y_count;
    let mut tile_number : i32 = 0;

    for y in 0..x_count {
        for x in 0..y_count{
            tiles.push(object::DefaultTile::new(

                (tile_number % 3) as u32,
                (-(resolution[0] as i32)/2 + x*width) as f32,
                (-(resolution[1] as i32)/2 + y*height) as f32,
                width as u32,
                height as u32,
                0.0));

            tile_number += 1;

        }
    }
    unsafe{

        render::gl::GenVertexArrays(4,vao.as_mut_ptr());
        render::gl::BindVertexArray(vao[0]);
        assert_ne!(vao, [0,0,0,0]);
        
        vbo = render::init_vbo_array();
        assert_ne!(vbo, [0,0,0,0]);

        render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[0]);
        //render::gl::BufferData(render::gl::ARRAY_BUFFER, std::mem::size_of_val(&databr) as isize, databr.as_ptr().cast(), render::gl::DYNAMIC_DRAW);

        render::init_tex_vertattribs();

        

        let vertex_shader_source = render::load_shader("vertex".to_owned());
        let fragment_shader_source = render::load_shader("fragment".to_owned());
        let geometry_shader_source = render::load_shader("geometry".to_owned());

        shader_program = render::create_shader_program(vertex_shader_source, fragment_shader_source, geometry_shader_source);
        render::gl::UseProgram(shader_program);

        println!("{}","Loading Textures...".green().italic());

        let mut paths : Vec<String> = Vec::new();

        paths.push("src/assets/floor_stone_1.png".to_owned());
        paths.push("src/assets/floor_stone_2.png".to_owned());
        paths.push("src/assets/floor_stone_1_oldtest.png".to_owned());
        
        
        texture_ids = render::load_textures(paths);
        render::gl::BindTexture(gl::TEXTURE_2D, texture_ids[0]);

        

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

            let mouse_state = render::sdl2::mouse::MouseState::new(&event_pump);
            let perspective = [mouse_state.x() as f32 / resolution[0] as f32, (resolution[1] as i32 - mouse_state.y()) as f32 / resolution[1] as f32];
            let perspective = [perspective[0]*2.0-1.0, perspective[1]*2.0-1.0];

            for tile in &mut tiles{


                let (texture_id, drawdata) = tile.get_draw(resolution, perspective);
                render::gl::BufferData(render::gl::ARRAY_BUFFER, std::mem::size_of_val(&drawdata) as isize, drawdata.as_ptr().cast(), render::gl::DYNAMIC_DRAW);
                render::gl::BindTexture(gl::TEXTURE_2D, texture_ids[texture_id as usize]);
                render::gl::DrawArrays(gl::TRIANGLE_STRIP, 0, (drawdata.len()/9) as i32);  

            }

            //render::gl::BufferData(render::gl::ARRAY_BUFFER, std::mem::size_of_val(&databl) as isize, databl.as_ptr().cast(), render::gl::DYNAMIC_DRAW);
            //render::gl::BindTexture(gl::TEXTURE_2D, texture_ids[1]);
            //render::gl::DrawArrays(gl::TRIANGLES, 0, (databl.len()/9) as i32);  

            window.gl_swap_window(); 
        }
        


    }



}
