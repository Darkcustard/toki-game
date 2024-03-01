

use std::{f32::consts::PI, prelude};

// Libs
use colored::Colorize;

use crate::{object::{Light, Projectile, Vec2, Vec3}, projectile_modifiers::SplitModifier};

// Locals
mod render;
mod object;
mod utility;
mod perlin_2d;
mod procedural;
mod enums;
mod traits;
mod projectile_modifiers;


use traits::CollidingBody;
use rand::{self, Rng};


//mod perlin_2d;



fn main() {

    println!("\n\n{}\n","Starting Toki".bright_cyan().underline());


    // Back end init
    const RESOLUTION: [u32;2] = [1920,1080];
    const FULLSCREEN : bool = true;

    println!("{}","Starting SDL context and video subsys...".green().italic());
    let sdl_context = render::sdl2::init().unwrap();
    let video_subsys = sdl_context.video().unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();
    

    
    println!("{}","Creating window...".green().italic());
    let mut window = render::create_window( &video_subsys, "Toki", RESOLUTION, FULLSCREEN);
    let gl_context = window.gl_create_context().unwrap();
    video_subsys.gl_set_swap_interval(0).unwrap();

    println!("{}", "Loading GL...".green().italic());
    render::gl::load_with(|s| video_subsys.gl_get_proc_address(s) as *const std::os::raw::c_void);
    


    // Variable Initialization
    let mut vao: [u32;4] = [0,0,0,0];
    let mut vbo: [u32;4] = [0,0,0,0];
    let mut fbo: [u32;4] = [0,0,0,0]; // 0 is environment, 1 is lighting data.
    let mut pipeline_textures : [u32;4] = [0,0,0,0]; // 0 is environment, 1 is lighting data.
    let screen_space : [f32;12] = [-1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0, 1.0, 1.0, 1.0, -1.0];
    
    let mut tile_shader_program : u32 = 0;
    let mut shadowcast_shader_program : u32 = 0;
    let mut simple_light_shader_program : u32 = 0;
    let mut circle_shader_program : u32 = 0;
    let mut light_multiplier_program : u32 = 0;

    let mut texture_ids = Vec::new();
    

    println!("{}","Building Shaders...".green().italic());

    // Create a Level
    let mut current_level = procedural::Level::new([50, 50], [0.1, 0.1]);
    
    // Form Edges from level for lighting and collisions.
    current_level.tiles_find_active_edges();
    current_level.form_polygon_edges_from_grid();
    current_level.calculate_polygon_vertices();
   



    unsafe{

        // Tile Buffer and VAO init
        render::gl::GenVertexArrays(4,vao.as_mut_ptr());
        render::gl::BindVertexArray(vao[0]);
        assert_ne!(vao, [0,0,0,0]);
        
        vbo = render::init_vbo_array();
        assert_ne!(vbo, [0,0,0,0]);

        render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[0]);
        render::init_tex_vertattribs();

        // Generate Framebuffers and textures for GPU pipeline
        render::init_framebuffers_and_textures(&mut fbo, &mut pipeline_textures, RESOLUTION);
        


        // Load and compile Shaders
        let tile_vertex_shader_source = render::load_shader("tile_vertex".to_owned());
        let tile_fragment_shader_source = render::load_shader("tile_fragment".to_owned());
        tile_shader_program = render::create_shader_program(tile_vertex_shader_source, tile_fragment_shader_source);

        let simple_lightmap_fragment_shader_source = render::load_shader("simple_light_fragment".to_owned());
        let simple_lightmap_vertex_shader_source = render::load_shader("simple_light_vertex".to_owned());
        simple_light_shader_program = render::create_shader_program(simple_lightmap_vertex_shader_source, simple_lightmap_fragment_shader_source);


        let circle_fragment_shader_source = render::load_shader("circle_fragment".to_owned());
        let circle_vertex_shader_source = render::load_shader("circle_vertex".to_owned());
        circle_shader_program = render::create_shader_program(circle_vertex_shader_source, circle_fragment_shader_source);

        let shadowcast_vertex_shader_source = render::load_shader("shadowcast_vertex".to_owned());
        let shadowcast_fragment_shader_source = render::load_shader("shadowcast_fragment".to_owned());
        shadowcast_shader_program = render::create_shader_program(shadowcast_vertex_shader_source, shadowcast_fragment_shader_source);

        let light_multiplier_vertex_shader_source = render::load_shader("light_multiplier_vertex".to_owned());
        let light_multiplier_fragment_shader_source = render::load_shader("light_multiplier_fragment".to_owned());
        light_multiplier_program = render::create_shader_program(light_multiplier_vertex_shader_source, light_multiplier_fragment_shader_source);


        // Circle drawing init
        render::gl::BindVertexArray(vao[2]);
        render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[2]);
        render::init_circle_vertattribs();

        // Configure Lighting VAO [1]
        render::gl::BindVertexArray(vao[1]);
        render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[1]);
        render::init_lightmap_vertattribs();

        let dummy_data: Vec<f32> = vec!(0.0; 1000000);
        gl::BufferData(gl::ARRAY_BUFFER, (dummy_data.len()*std::mem::size_of::<f32>()) as isize, dummy_data.as_ptr().cast(), gl::DYNAMIC_DRAW);


        // Configure light multiplier Buffer and VAO
        render::gl::BindVertexArray(vao[3]);
        render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[3]);
        render::init_light_multiplier_vertattribs();





        // // Create Texture and new framebuffer
        // render::gl::GenTextures(1, &mut lightmap_texture);
        // render::gl::GenFramebuffers(1, &mut lightmap_framebuffer);

        // // Init Texture
        // render::gl::BindTexture(render::gl::TEXTURE_2D, lightmap_texture);
        // render::gl::TexImage2D(render::gl::TEXTURE_2D, 0, render::gl::RGBA as i32, RESOLUTION[0] as i32, RESOLUTION[1] as i32, 0, render::gl::RGBA, render::gl::UNSIGNED_BYTE, std::ptr::null());
        // render::gl::TexParameteri(render::gl::TEXTURE_2D, render::gl::TEXTURE_MIN_FILTER, render::gl::LINEAR as i32);
        // render::gl::TexParameteri(render::gl::TEXTURE_2D, render::gl::TEXTURE_MAG_FILTER, render::gl::LINEAR as i32);

        // // Attach Frame Buffer to Texture
        // render::gl::BindFramebuffer(render::gl::FRAMEBUFFER, lightmap_framebuffer);
        // render::gl::FramebufferTexture2D(render::gl::FRAMEBUFFER, render::gl::COLOR_ATTACHMENT0, render::gl::TEXTURE_2D, lightmap_texture, 0);

        //render::gl::UseProgram(lightmap_shader_program);


        // Textures
        println!("{}","Loading Textures...".green().italic());

        let mut paths : Vec<String> = Vec::new();

        paths.push("src/assets/floor_stone_bricks_1.png".to_owned());
        paths.push("src/assets/floor_stone_1.png".to_owned());
        paths.push("src/assets/floor_stone_1_oldtest.png".to_owned());
        paths.push("src/assets/wall_stone_1.png".to_owned());
        paths.push("src/assets/wall_stone_bottom_1.png".to_owned());
        paths.push("src/assets/debug_temp.png".to_owned());
        texture_ids = render::load_textures(paths);

        //render::gl::Enable(gl::DEPTH_TEST);
        println!("{} {}","Gl Error Code:".italic().green(),render::gl::GetError());

    }


    let mut lights : Vec<Light> = Vec::new();

    // Player's Light
    lights.push(object::Light::new(Vec2::new(0.0, 0.0), Vec3::new(1.0, 0.9, 0.9), 0.5, 0.4));

    let mut rng = rand::thread_rng();
    // Create n lights
    for i in 0..5{
        lights.push(object::Light::new(

            Vec2::new(rng.gen_range(0.0..5.0), rng.gen_range(0.0..5.0)),
            Vec3::new(rng.gen_range(0.0..1.0), rng.gen_range(0.0..1.0), rng.gen_range(0.0..1.0)),
            rng.gen_range(0.0..1.5),
            rng.gen_range(0.0..1.5)

        ))
    }    


    // Time Trackers
    let mut time: f64 = 0.0;
    let mut clock : object::Clock = object::Clock::new();


    // Create projectiles
    let mut projectiles : Vec<object::Projectile> = Vec::new();
    // for x in 0..500{

    //     projectiles.push(

    //         object::Projectile::new(

    //             Vec2::new(rng.gen_range(0.0..5.0), rng.gen_range(0.0..5.0)),
    //             Vec2::new(rng.gen_range(-5.0..5.0), rng.gen_range(-5.0..5.0)),
    //             0.0,
    //             //rng.gen_range(1.0..1000.0),
    //             30.0,
    //             //rng.gen_range(0.005..0.5),
    //             rng.gen_range(0.01..0.1),
    //             Vec3::new(rng.gen_range(0.0..1.0), rng.gen_range(0.0..1.0), rng.gen_range(0.0..1.0)),
    //             enums::ProjectileLight::None,
    //             enums::Affiliation::Enemy,

    //         )


    //     );

    // }


    // Player 
    let mut player = object::Player::new(object::Vec2::new(2.00, 2.00), object::Vec2::new(0.09, 0.09));

    // Batch Texture rendering handler
    let mut texture_renderer = object::TextureRenderer::new();

    // Clear and Add Tiledata to renderer
    texture_renderer.clear();
    for tile in &current_level.tiles{
        texture_renderer.targets.push(tile.get_drawdata());
    }
    texture_renderer.calculate_render_data();


    let debug = false;
    println!("{}","Starting Gameloop...".green().italic());

    'gameloop: loop {


        // Track Time
        let dt = clock.update();
        time += dt;

        if debug { clock.start_benchmark() }
        

        // Player updating
        player.handle_keyboard_inputs(&event_pump);
        player.update(dt as f32);
        player.resolve_terrain_collisions(&current_level);        

        if debug { println!("Player Handling Time : {}ms.", clock.millis_since_benchmark()) }
        

        let perspective = player.get_perspective();
        lights[0].set_pos(&object::Vec2::new(perspective[0], perspective[1]));

        // Handle Events
        for event in event_pump.poll_iter() {

            match event {

                sdl2::event::Event::Quit { .. } => break 'gameloop,
                _ => {}                
            }
        }


        unsafe { 

            if debug { clock.start_benchmark() }

            // Clear Buffers and draw BG
            render::gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            render::gl::Clear(gl::DEPTH_BUFFER_BIT);
            render::gl::Clear(gl::COLOR_BUFFER_BIT);

            if debug { println!(" light calculation time 1 : {}ms", clock.millis_since_benchmark() ) }
            
            // Configure program for lightmap and Draw...
            render::gl::UseProgram(shadowcast_shader_program);
            render::gl::BindVertexArray(vao[1]);
            render::gl::BindBuffer(gl::ARRAY_BUFFER, vbo[1]);
            render::gl::BindFramebuffer(render::gl::FRAMEBUFFER, fbo[1]);
            render::gl::ClearColor(0.1, 0.1, 0.1, 1.0);
            render::gl::Clear(gl::DEPTH_BUFFER_BIT);
            render::gl::Clear(render::gl::COLOR_BUFFER_BIT);
            let lightmap_perspective_pos = gl::GetUniformLocation(shadowcast_shader_program, std::ffi::CString::new("perspective").expect("CString::new failed").as_ptr());
            render::gl::Uniform2f(lightmap_perspective_pos, perspective[0], perspective[1]);
            let lightmap_resolution_pos = render::gl::GetUniformLocation(shadowcast_shader_program, std::ffi::CString::new("window_resolution").expect("CString::new failed").as_ptr());
            render::gl::Uniform2f(lightmap_resolution_pos, RESOLUTION[0] as f32, RESOLUTION[1] as f32);
            render::gl::Enable(render::gl::BLEND);
            render::gl::BlendFunc(render::gl::SRC_ALPHA, render::gl::ONE);



            if debug { println!(" light calculation time 4 : {}ms", clock.millis_since_benchmark() ) }


            // Recalculate Necessary visibility polygons and send data to shaders
            let mut data_pointer: isize = 0;
            let mut vertex_count: i32 = 0;

            for light in &mut lights{

                if light.pos == light.pos_last_tick{

                    let new_data_size = ( light.visibility_polygon.len() * std::mem::size_of::<f32>() ) as isize;
                    render::gl::BufferSubData(gl::ARRAY_BUFFER, data_pointer, new_data_size, light.visibility_polygon.as_ptr().cast() );
                    
                    data_pointer += new_data_size; 
                    vertex_count += (light.visibility_polygon.len() / 8) as i32;
                
                
                }
                
                else{

                    // Light has moved, recalculate
                    let light_data: Vec<f32> = current_level.get_visibility_polygon_from_light(light); 
                    let new_data_size = (light_data.len()*std::mem::size_of::<f32>()) as isize;

                    render::gl::BufferSubData(gl::ARRAY_BUFFER, data_pointer, new_data_size, light_data.as_ptr().cast() );
                    
                    vertex_count += (light_data.len() / 8) as i32;
                    data_pointer += new_data_size; 
                    light.visibility_polygon = light_data;
                }

                // Update light
                light.update()

            }


            render::gl::DrawArrays(gl::TRIANGLES, 0, vertex_count);
            render::gl::Disable(render::gl::BLEND);
            render::gl::ActiveTexture(gl::TEXTURE1);
            render::gl::BindTexture(gl::TEXTURE_2D, pipeline_textures[1]);
            gl::CopyTexSubImage2D(gl::TEXTURE_2D, 0, 0, 0, 0, 0, RESOLUTION[0] as i32, RESOLUTION[1] as i32);


            if debug { println!(" light calculation time 5 : {}ms", clock.millis_since_benchmark() ) }

            






            // Configure program for tiles and Draw...
            render::gl::UseProgram(tile_shader_program);
            render::gl::BindVertexArray(vao[0]);
            render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[0]);
            render::gl::BindFramebuffer(render::gl::FRAMEBUFFER, fbo[0]);
            render::gl::ActiveTexture(gl::TEXTURE0);

            // Send Perspective to shader
            let tile_perspective_pos = gl::GetUniformLocation(tile_shader_program, std::ffi::CString::new("perspective").expect("CString::new failed").as_ptr());
            render::gl::Uniform2f(tile_perspective_pos, perspective[0], perspective[1]);
            let tile_resolution_pos = render::gl::GetUniformLocation(tile_shader_program, std::ffi::CString::new("window_resolution").expect("CString::new failed").as_ptr());
            render::gl::Uniform2f(tile_resolution_pos, RESOLUTION[0] as f32, RESOLUTION[1] as f32);

            // Draw Batch Tiles
            for texture_group in &texture_renderer.render_data {

                let (texture_id, vertex_data ) = texture_group;
            
                // Bind Texture
                render::gl::BindTexture(gl::TEXTURE_2D, texture_ids[*texture_id as usize]);
                
                // Make sure uniforms are set
                gl::Uniform1i(gl::GetUniformLocation(tile_shader_program, std::ffi::CString::new("tile_texture").expect("CString::new failed").as_ptr()), 0);

                render::gl::BufferData(render::gl::ARRAY_BUFFER,  (vertex_data.len() * std::mem::size_of::<f32>()) as isize, vertex_data.as_ptr() as *const std::ffi::c_void, render::gl::STATIC_DRAW);


                // Draw Tiles
                render::gl::DrawArrays(gl::TRIANGLES, 0, (vertex_data.len()/5) as i32); 
            }


            // Draw Player
            render::gl::BindTexture(gl::TEXTURE_2D, texture_ids[player.texture_id as usize]);
            let vertex_data = player.get_drawdata().data;
            render::gl::BufferData(render::gl::ARRAY_BUFFER,  (vertex_data.len() * std::mem::size_of::<f32>()) as isize, vertex_data.as_ptr().cast(), render::gl::DYNAMIC_DRAW);
            render::gl::DrawArrays(gl::TRIANGLES, 0, (vertex_data.len()/5) as i32); 

            //self.player.draw(&texture_ids);            



            //println!("{} {} {} {}", projectile_data[0], projectile_data[1], projectile_data[2], projectile_data[3]);
            gl::UseProgram(circle_shader_program);

            // Draw Projectiles

            // Send Uniforms
            let circle_perspective_pos = gl::GetUniformLocation(circle_shader_program, std::ffi::CString::new("perspective").expect("CString::new failed").as_ptr() );
            gl::Uniform2f(circle_perspective_pos, perspective[0] as f32, perspective[1] as f32);
            let circle_resolution_pos = gl::GetUniformLocation(circle_shader_program, std::ffi::CString::new("window_resolution").expect("CString::new failed").as_ptr() );
            gl::Uniform2f(circle_resolution_pos, RESOLUTION[0] as f32, RESOLUTION[1] as f32);

            gl::BindVertexArray(vao[2]);
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo[2]);

            let mut projectile_data : Vec<f32> = Vec::new();
            let mut i = 0;
            let projectile_count = projectiles.len();

            let mouse_dir = player.get_mouse_position(&event_pump, &RESOLUTION);

            if player.get_mouse_buttons(&event_pump).1{
                projectiles = Vec::new();
            }

            if clock.tick % 5 == 0{
                if player.get_mouse_buttons(&event_pump).0{

                    projectiles.push(

                        object::Projectile::new(

                        player.center.copy(),
                        mouse_dir,
                        0.0,
                        //rng.gen_range(1.0..1000.0),
                        150.0,
                        //rng.gen_range(0.005..0.5),
                        rng.gen_range(0.01..0.05),
                        Vec3::new(rng.gen_range(0.0..1.0), rng.gen_range(0.0..1.0), rng.gen_range(0.0..1.0)),
                        enums::ProjectileLight::None,
                        enums::Affiliation::Enemy,
                        vec!(
                            
                            enums::ProjectileModifier::Default(projectile_modifiers::DefaultModifier::new()),
                            enums::ProjectileModifier::Split(projectile_modifiers::SplitModifier::new(
                                
                                1,20,1.0,vec!(enums::ProjectileModifier::Default(projectile_modifiers::DefaultModifier::new())
                            
                            ))),

                            //enums::ProjectileModifier::Bounce(projectile_modifiers::BounceModifier::new(2)),
                            
                            ),
                        )
                    )
                }
            }
            
            let mut projectiles_to_remove : Vec<usize> = Vec::new();
            let mut projectiles_to_split : Vec<usize> = Vec::new();

            let mut removed = 0;

            // Update projectiles
            for i in 0..projectiles.len(){
            
                let projectile = &mut projectiles[i];
                projectile.update(dt as f32);
                projectile.resolve_terrain_collisions(&current_level);

                // Modifier flags
                let mut mod_split : bool = false;

                // Handle modifiers
                for modifier in &mut projectile.modifiers{

                    match modifier{

                        enums::ProjectileModifier::Split(split_modifier) => { 
                            if split_modifier.scheduled{
                                mod_split = true;
                                split_modifier.scheduled = false;
                            };
                        }

                        _ => {}
                    }
                }

                // Handle modifier flags
                if mod_split{ projectiles_to_split.push(i) }




                if !projectile.alive { projectiles_to_remove.push(i) }
                projectile_data.extend(projectile.get_drawdata());

            }




            // Handle projectile splitting
            let mut new_projectiles : Vec<Projectile> = Vec::new();

            for index in projectiles_to_split{

                let projectile = &projectiles[index];
                let mut split_modifier: SplitModifier = SplitModifier::new(0, 0,0.0, Vec::new());
                
                // Access split modifier to acquire split data
                for modifier in &projectile.modifiers{

                    match modifier{

                        enums::ProjectileModifier::Split(x) => { 
                            split_modifier = x.copy();
                        }

                        _ => {}
                    }
                }

                let fragment_count = split_modifier.fragments;
                let increment = std::f32::consts::PI*2.0 / fragment_count as f32;
                

                // Create new projectiles
                for i in 0..fragment_count{

                    let angle = increment * i as f32;
                    
                    new_projectiles.push(Projectile::new( 

                        projectile.pos.copy(),
                        Vec2::new(angle.cos(), angle.sin()),
                        projectile.damage,
                        projectile.speed,
                        projectile.radius * split_modifier.radius_coeff,
                        projectile.color.copy(),
                        projectile.light.copy(),
                        projectile.team.copy(),
                        split_modifier.get_mutated_child_modifiers(),

                        
                        )
                    )
                    

                }
            }

            projectiles.extend(new_projectiles);




            // Remove projectiles
            for i in projectiles_to_remove{
                projectiles.remove(i-removed);
                removed += 1
            }

            
            gl::BufferData(gl::ARRAY_BUFFER, (std::mem::size_of::<f32>()*projectile_data.len()) as isize, projectile_data.as_mut_ptr().cast(), gl::DYNAMIC_DRAW);
            gl::DrawArrays(gl::TRIANGLES, 0, (projectile_data.len()/5) as i32);

            // Send environment to texture
            render::gl::ActiveTexture(render::gl::TEXTURE0);
            render::gl::BindTexture(gl::TEXTURE_2D, pipeline_textures[0]);
            gl::CopyTexSubImage2D(gl::TEXTURE_2D, 0, 0, 0, 0, 0, RESOLUTION[0] as i32, RESOLUTION[1] as i32);
            

            render::gl::UseProgram(light_multiplier_program);
            render::gl::BindFramebuffer(render::gl::FRAMEBUFFER, 0);
            render::gl::BindBuffer(render::gl::ARRAY_BUFFER, vbo[3]);
            render::gl::BindVertexArray(vao[3]);
            
            gl::Uniform1i(gl::GetUniformLocation(light_multiplier_program, std::ffi::CString::new("environment_texture").expect("CString::new failed").as_ptr()), 0);
            gl::Uniform1i(gl::GetUniformLocation(light_multiplier_program, std::ffi::CString::new("light_texture").expect("CString::new failed").as_ptr()), 1);
            let light_multiplier_resolution_pos = render::gl::GetUniformLocation(light_multiplier_program, std::ffi::CString::new("window_resolution").expect("CString::new failed").as_ptr());
            render::gl::Uniform2f(light_multiplier_resolution_pos, RESOLUTION[0] as f32, RESOLUTION[1] as f32);
            
            
            render::gl::BufferData(render::gl::ARRAY_BUFFER, (screen_space.len()*std::mem::size_of::<f32>()) as isize, screen_space.as_ptr().cast(), render::gl::DYNAMIC_DRAW);
            render::gl::DrawArrays(render::gl::TRIANGLES, 0, (screen_space.len()/2) as i32);












            // Window refresh and fps counter
            let fps = 1.0/dt;
            let title = "Toki Game | ".to_owned() + &fps.round().to_string() + " fps";
            window.set_title(&title).expect("Failed to Set title");

            if debug { clock.start_benchmark() }
            window.gl_swap_window(); 
            if debug { println!("window refresh time: {}ms", clock.millis_since_benchmark())}
        }
        


    }



}
