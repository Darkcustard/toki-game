

use std::thread::current;

// Libs
use colored::Colorize;
use sdl2::libc::select;

use crate::object::{Light, Vec3, Vec2};

// Locals
mod render;
mod object;
mod utility;
mod perlin_2d;
mod procedural;
use rand::{self, RngCore, Rng};


//mod perlin_2d;



fn main() {

    println!("\n\n{}\n","Starting Toki".bright_cyan().underline());


    // Back end init
    const resolution: [u32;2] = [1000,1000];

    println!("{}","Starting SDL context and video subsys...".green().italic());
    let sdl_context = render::sdl2::init().unwrap();
    let video_subsys = sdl_context.video().unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();
    
    println!("{}","Creating window...".green().italic());
    let mut window = render::create_window(sdl_context, &video_subsys, "Toki", resolution);
    let gl_context = window.gl_create_context().unwrap();

    println!("{}", "Loading GL...".green().italic());
    render::gl::load_with(|s| video_subsys.gl_get_proc_address(s) as *const std::os::raw::c_void);
    


    // Variable Initialization
    let mut vao: [u32;4] = [0,0,0,0];
    let mut vbo: [u32;4] = [0,0,0,0];

    let mut tile_shader_program : u32 = 0;
    let mut lightmap_shader_program : u32 = 0;

    let mut texture_ids = Vec::new();
    let mut lightmap_texture : u32 = 0;
    let mut lightmap_framebuffer : u32 = 0;
    

    println!("{}","Building Shaders...".green().italic());

    // Create a Level
    let mut current_level = procedural::Level::new([50, 50], [0.1, 0.1]);
    current_level.tiles_find_active_edges();

    for tile in &current_level.tiles{

        if tile.solid{
            println!(" top : {}  right : {}  down : {}  left : {} X {} Y {} ", tile.active_edges[0], tile.active_edges[1], tile.active_edges[2], tile.active_edges[3], tile.pos.x, tile.pos.y)
        }
    }
    

   



    unsafe{

        // Tile Buffer and VAO init
        render::gl::GenVertexArrays(4,vao.as_mut_ptr());
        render::gl::BindVertexArray(vao[0]);
        assert_ne!(vao, [0,0,0,0]);
        
        vbo = render::init_vbo_array();
        assert_ne!(vbo, [0,0,0,0]);

        render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[0]);
        //render::gl::BufferData(render::gl::ARRAY_BUFFER, std::mem::size_of_val(&databr) as isize, databr.as_ptr().cast(), render::gl::DYNAMIC_DRAW);
        
        render::init_tex_vertattribs();

        

        // Texture Drawing Program
        let tile_vertex_shader_source = render::load_shader("tile_vertex".to_owned());
        let tile_fragment_shader_source = render::load_shader("tile_fragment".to_owned());
        tile_shader_program = render::create_shader_program(tile_vertex_shader_source, tile_fragment_shader_source);




        // Lighting Engine

        // Configure Lighting VAO [1]
        render::gl::BindVertexArray(vao[1]);
        render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[1]);
        render::init_lightmap_vertattribs();


        // Send Vetices to lightmapbuffer
        let screen_vertices : [f32; 8] = [-1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0];
        render::gl::BufferData(render::gl::ARRAY_BUFFER, std::mem::size_of_val(&screen_vertices) as isize, screen_vertices.as_ptr().cast(), render::gl::DYNAMIC_DRAW);


        // Create Texture and new framebuffer
        render::gl::GenTextures(1, &mut lightmap_texture);
        render::gl::GenFramebuffers(1, &mut lightmap_framebuffer);

        // Init Texture
        render::gl::BindTexture(render::gl::TEXTURE_2D, lightmap_texture);
        render::gl::TexImage2D(render::gl::TEXTURE_2D, 0, render::gl::RGBA as i32, resolution[0] as i32, resolution[1] as i32, 0, render::gl::RGBA, render::gl::UNSIGNED_BYTE, std::ptr::null());
        render::gl::TexParameteri(render::gl::TEXTURE_2D, render::gl::TEXTURE_MIN_FILTER, render::gl::LINEAR as i32);
        render::gl::TexParameteri(render::gl::TEXTURE_2D, render::gl::TEXTURE_MAG_FILTER, render::gl::LINEAR as i32);


        // Attach Frame Buffer to Texture
        render::gl::BindFramebuffer(render::gl::FRAMEBUFFER, lightmap_framebuffer);
        render::gl::FramebufferTexture2D(render::gl::FRAMEBUFFER, render::gl::COLOR_ATTACHMENT0, render::gl::TEXTURE_2D, lightmap_texture, 0);

        // Check if the framebuffer is complete
        //let status = gl::CheckFramebufferStatus(gl::FRAMEBUFFER);
        //if status != gl::FRAMEBUFFER_COMPLETE {
         //   println!("Framebuffer is not complete");
        //} else {
         //   println!("Framebuffer is complete");
        //}

        // Build Shader Program
        let lightmap_vertex_shader_source = render::load_shader("lightmap_vertex".to_owned());
        let lightmap_fragment_shader_source = render::load_shader("lightmap_fragment".to_owned());
        lightmap_shader_program = render::create_shader_program(lightmap_vertex_shader_source, lightmap_fragment_shader_source);
        //render::gl::UseProgram(lightmap_shader_program);






        // Textures
        println!("{}","Loading Textures...".green().italic());

        let mut paths : Vec<String> = Vec::new();

        paths.push("src/assets/floor_stone_bricks_1.png".to_owned());
        paths.push("src/assets/floor_stone_1.png".to_owned());
        paths.push("src/assets/floor_stone_1_oldtest.png".to_owned());
        paths.push("src/assets/wall_stone_1.png".to_owned());
        paths.push("src/assets/wall_stone_bottom_1.png".to_owned());
        texture_ids = render::load_textures(paths);



        //render::gl::Enable(gl::DEPTH_TEST);
        println!("{} {}","Gl Error Code:".italic().green(),render::gl::GetError());
        

        

    }


    let mut lights : Vec<Light> = Vec::new();
    let mut rng = rand::thread_rng();
    
    for i in 0..rng.gen_range(5..10){

        let r = rng.gen::<f32>();
        let g = rng.gen::<f32>();
        let b = rng.gen::<f32>();

        let x = rng.gen::<f32>() * 5.0;
        let y = rng.gen::<f32>() * 5.0;

        let r = rng.gen::<f32>();
        let br = rng.gen::<f32>() ;


        lights.push(object::Light::new(Vec3::new(r, g, b), Vec2::new(x, y), r, br));

    }


    // Time Trackers
    let mut time: f64 = 0.0;
    let mut clock : object::Clock = object::Clock::new();

    // Player 
    let mut player = object::Player::new(object::Vec2::new(1.0, 1.0), object::Vec2::new(0.1, 0.1));


    // Batch Texture rendering handler
    let mut TextureRenderer = object::TextureRenderer::new();

    // Clear and Add Tiledata to renderer
    TextureRenderer.clear();
    for tile in &current_level.tiles{
        TextureRenderer.targets.push(tile.get_drawdata());
    }
    TextureRenderer.calculate_render_data();


    
    println!("{}","Starting Gameloop...".green().italic());

    'gameloop: loop {


        // Track Time
        let dt = clock.update();
        time += dt;

        player.handle_keyboard_inputs(&event_pump, dt as f32);
        lights[0].pos = player.pos.copy();


        let perspective = player.pos.to_array();

        // Handle Events
        for event in event_pump.poll_iter() {

            match event {

                sdl2::event::Event::Quit { .. } => break 'gameloop,
                _ => {}                
            }
        }


    
        // Add Light Sources to Vectors
        let mut colours : Vec<f32> = Vec::new();
        let mut positions : Vec<f32> = Vec::new();
        let mut radii : Vec<f32> = Vec::new();
        let mut brightnesses : Vec<f32> = Vec::new();
        

        for light in lights.as_slice() {

            colours.extend(light.color.to_array());
            positions.extend(light.pos.to_array());
            radii.push(light.radius);
            brightnesses.push(light.brightness);

        }

        let mut light_count: i32 = radii.len() as i32;



        unsafe { 



            // Clear Buffers and draw BG
            render::gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            render::gl::Clear(gl::DEPTH_BUFFER_BIT);
            render::gl::Clear(gl::COLOR_BUFFER_BIT);

            
            // Configure program for lightmap and Draw...
            render::gl::UseProgram(lightmap_shader_program);
            render::gl::BindVertexArray(vao[1]);
            render::gl::BindBuffer(gl::ARRAY_BUFFER, vbo[1]);
            render::gl::BindFramebuffer(render::gl::FRAMEBUFFER, lightmap_framebuffer);

            // get Light uniform locations
            let (color_pos, position_pos, radius_pos, brightness_pos, count_pos, perspective_pos, wall_position_pos) = render::get_lighting_uniform_locations(lightmap_shader_program);
            

            // Send Current Light data to shaders
            render::gl::Uniform3fv(color_pos, light_count, colours.as_ptr());
            render::gl::Uniform2fv(position_pos, light_count, positions.as_ptr());
            render::gl::Uniform1fv(radius_pos, light_count, radii.as_ptr());
            render::gl::Uniform1fv(brightness_pos, light_count, brightnesses.as_ptr());
            render::gl::Uniform2f(perspective_pos, perspective[0], perspective[1]);
            render::gl::Uniform1i(count_pos, light_count);
            render::gl::Uniform1fv(wall_position_pos, current_level.walls.len() as i32, current_level.walls.as_ptr());

            // Draw lightmap to frame buffer
            render::gl::DrawArrays(gl::TRIANGLE_STRIP, 0, 4);
            let mut pixels : Vec<f32> = vec![0.0; (resolution[0]*resolution[1]) as usize*4];

            // Write lightmap framebuffer to texture
            gl::ReadPixels(0, 0, resolution[0] as i32, resolution[1] as i32, gl::RGBA, gl::UNSIGNED_BYTE, pixels.as_ptr() as *mut std::ffi::c_void );
            render::gl::ActiveTexture(gl::TEXTURE1);
            render::gl::BindTexture(gl::TEXTURE_2D, lightmap_texture);
            gl::TexImage2D(gl::TEXTURE_2D, 0, gl::RGBA as i32, resolution[0] as i32, resolution[1] as i32,  0, gl::RGBA, gl::UNSIGNED_BYTE, pixels.as_ptr() as *mut std::ffi::c_void);






            // Configure program for tiles and Draw...
            render::gl::UseProgram(tile_shader_program);
            render::gl::BindVertexArray(vao[0]);
            render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[0]);
            render::gl::BindFramebuffer(render::gl::FRAMEBUFFER, 0);
            render::gl::ActiveTexture(gl::TEXTURE0);

            // Send Perspective to shader
            let perspective_pos = gl::GetUniformLocation(tile_shader_program, std::ffi::CString::new("perspective").expect("CString::new failed").as_ptr());
            render::gl::Uniform2f(perspective_pos, perspective[0], perspective[1]);

            

            // Draw Batch Tiles
            for texture_group in &TextureRenderer.render_data {

                let (texture_id, vertex_data ) = texture_group;
            
                // Bind Texture
                render::gl::BindTexture(gl::TEXTURE_2D, texture_ids[*texture_id as usize]);
                
                // Make sure uniforms are set
                gl::Uniform1i(gl::GetUniformLocation(tile_shader_program, std::ffi::CString::new("tile_texture").expect("CString::new failed").as_ptr()), 0);
                gl::Uniform1i(gl::GetUniformLocation(tile_shader_program, std::ffi::CString::new("light_texture").expect("CString::new failed").as_ptr()), 1);

                render::gl::BufferData(render::gl::ARRAY_BUFFER,  (vertex_data.len() * std::mem::size_of::<f32>()) as isize, vertex_data.as_ptr() as *const std::ffi::c_void, render::gl::STATIC_DRAW);


                // Draw Tiles
                render::gl::DrawArrays(gl::TRIANGLES, 0, (vertex_data.len()/5) as i32); 
            }

            // Draw Player
            render::gl::BindTexture(gl::TEXTURE_2D, texture_ids[player.texture_id as usize]);
            let vertex_data = player.get_drawdata().data;
            render::gl::BufferData(render::gl::ARRAY_BUFFER,  (vertex_data.len() * std::mem::size_of::<f32>()) as isize, vertex_data.as_ptr() as *const std::ffi::c_void, render::gl::DYNAMIC_DRAW);
            render::gl::DrawArrays(gl::TRIANGLES, 0, (vertex_data.len()/5) as i32); 


            

            // Window refresh and fps counter
            let fps = 1.0/dt;
            let title = "Toki Game | ".to_owned() + &fps.round().to_string() + " fps";
            window.set_title(&title).expect("Failed to Set title");
            window.gl_swap_window(); 
        }
        


    }



}
