pub use gl;
pub use sdl2::{self, video::Window, Sdl, VideoSubsystem};
//use colored::Colorize;
use image::io::Reader as ImageReader;


pub fn create_window( video_subsys : &VideoSubsystem, title: &str, resolution : [u32;2], fullscreen : bool) -> Window {

    if fullscreen{
        let window = video_subsys.window(title, resolution[0], resolution[1])
            .position_centered()
            .input_grabbed()
            .opengl()
            .fullscreen()
            .build()
            .expect("Failed To Create Window");  

        window 
    }
    else{

        let window = video_subsys.window(title, resolution[0], resolution[1])
            .position_centered()
            .input_grabbed()
            .opengl()
            .build()
            .expect("Failed To Create Window");  

        window 

    }

}



pub unsafe fn init_vbo_array() -> [u32;4]{
    
    let mut vbos: [u32;4] = [0,0,0,0];
    gl::GenBuffers(4, vbos.as_mut_ptr());
    gl::BindBuffer(gl::ARRAY_BUFFER, vbos[0]);

    vbos
    
    

}

pub unsafe fn init_framebuffers_and_textures( framebuffers : &mut [u32;4], textures : &mut [u32;4], RESOLUTION : [u32;2] ) {

    // Create Texture and new framebuffer
    gl::GenTextures(4, textures.as_mut_ptr());
    gl::GenFramebuffers(4, framebuffers.as_mut_ptr());


    for i in 0..textures.len(){

        let texture = textures[i];

        // Init Texture
        gl::BindTexture(gl::TEXTURE_2D, texture);
        gl::TexImage2D(gl::TEXTURE_2D, 0, gl::RGBA as i32, RESOLUTION[0] as i32, RESOLUTION[1] as i32, 0, gl::RGBA, gl::UNSIGNED_BYTE, std::ptr::null());
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);

        // Attach Frame Buffer to Texture
        gl::BindFramebuffer(gl::FRAMEBUFFER, framebuffers[i]);
        gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, texture, 0);

    }


}

pub unsafe fn init_light_multiplier_vertattribs() {

    gl::VertexAttribPointer(
        0, 
        2,
        gl::FLOAT,
        gl::FALSE,
        (2*std::mem::size_of::<f32>()) as i32,
        0 as *const _,

    );

    gl::EnableVertexAttribArray(0);

}



pub unsafe fn init_circle_vertattribs() {

    // X, Y
    // R G B

    gl::VertexAttribPointer(
        0, 
        2,
        gl::FLOAT,
        gl::FALSE,
        (5*std::mem::size_of::<f32>()) as i32,
        0 as *const _,

    );

    gl::EnableVertexAttribArray(0);

    gl::VertexAttribPointer(
        1, 
        3,
        gl::FLOAT,
        gl::FALSE,
        (5*std::mem::size_of::<f32>()) as i32,
        (2*std::mem::size_of::<f32>()) as *const _,

    );

    
    gl::EnableVertexAttribArray(1);

}

pub unsafe fn init_simple_lightmap_vertattribs(){

    //




}



pub unsafe fn init_tex_vertattribs( ) {

    // X Y Z
    // TEXTURE X & Y

    gl::VertexAttribPointer(
        0, 
        3,
        gl::FLOAT,
        gl::FALSE,
        (5*std::mem::size_of::<f32>()) as i32,
        0 as *const _,

    );

    gl::EnableVertexAttribArray(0);


    gl::VertexAttribPointer(
        1, 
        2,
        gl::FLOAT,
        gl::FALSE,
        (5*std::mem::size_of::<f32>()) as i32,
        (3*std::mem::size_of::<f32>()) as *const _,

    );


    gl::EnableVertexAttribArray(1);



}

pub unsafe fn init_lightmap_vertattribs() {
    // X, Y
    gl::VertexAttribPointer(
        0,
        2,
        gl::FLOAT,
        gl::FALSE,
        (8 * std::mem::size_of::<f32>()) as i32,
        0 as *const _,
    );
    gl::EnableVertexAttribArray(0);

    // light X, Y
    gl::VertexAttribPointer(
        1,
        2,
        gl::FLOAT,
        gl::FALSE,
        (8 * std::mem::size_of::<f32>()) as i32,
        (2 * std::mem::size_of::<f32>()) as *const _,
    );
    gl::EnableVertexAttribArray(1);

    // light R, G, B
    gl::VertexAttribPointer(
        2,
        3,
        gl::FLOAT,
        gl::FALSE,
        (8 * std::mem::size_of::<f32>()) as i32,
        (4 * std::mem::size_of::<f32>()) as *const _,
    );
    gl::EnableVertexAttribArray(2);

    gl::VertexAttribPointer(
        3,
        1,
        gl::FLOAT,
        gl::FALSE,
        (8 * std::mem::size_of::<f32>()) as i32,
        (7 * std::mem::size_of::<f32>()) as *const _,
    );

    gl::EnableVertexAttribArray(3);

}




pub fn load_shader( shader_name : String ) -> String {

    let shaderfile = std::fs::read_to_string("src/shader/".to_owned()+&shader_name+".vert").expect("Failed to read vertex shader.");
    shaderfile
}

pub unsafe fn create_shader_program( vertex_shader_source : String, fragment_shader_source : String) -> u32 {


        // Create and compile shaders
        let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);
        assert_ne!(vertex_shader, 0);


        gl::ShaderSource(
            vertex_shader,
            1,
            &(vertex_shader_source.as_bytes().as_ptr().cast()),
            &(vertex_shader_source.len().try_into().unwrap()),
          );


        gl::CompileShader(vertex_shader);



        let mut success = 0;
        gl::GetShaderiv(vertex_shader, gl::COMPILE_STATUS, &mut success);

        if success == 0 {
            let mut v: Vec<u8> = Vec::with_capacity(1024);
            let mut log_len = 0_i32;
            gl::GetShaderInfoLog(
              vertex_shader,
              1024,
              &mut log_len,
              v.as_mut_ptr().cast(),
            );
            v.set_len(log_len.try_into().unwrap());
            panic!("Vertex Compile Error: {}", String::from_utf8_lossy(&v));

        }


        // Create Fragment Shader
        let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
        assert_ne!(fragment_shader, 0);

        gl::ShaderSource(
            fragment_shader,
            1,
            &(fragment_shader_source.as_bytes().as_ptr().cast()),
            &(fragment_shader_source.len().try_into().unwrap()),
        );

        gl::CompileShader(fragment_shader);



        let mut success = 0;
        gl::GetShaderiv(fragment_shader, gl::COMPILE_STATUS, &mut success);
        if success == 0 {
        let mut v: Vec<u8> = Vec::with_capacity(2048);
        let mut log_len = 0_i32;
        gl::GetShaderInfoLog(
            fragment_shader,
            1024,
            &mut log_len,
            v.as_mut_ptr().cast(),
        );
        v.set_len(log_len.try_into().unwrap());
        panic!("Fragment Compile Error: {}", String::from_utf8_lossy(&v));
        }



        // // Create Geometry Shader
        // let geometry_shader = gl::CreateShader(gl::GEOMETRY_SHADER);
        // assert_ne!(geometry_shader, 0);

        // gl::ShaderSource(
        //     geometry_shader,
        //     1,
        //     &(geometry_shader_source.as_bytes().as_ptr().cast()),
        //     &(geometry_shader_source.len().try_into().unwrap()),
        // );

        // gl::CompileShader(geometry_shader);


        // let mut success = 0;
        // gl::GetShaderiv(geometry_shader, gl::COMPILE_STATUS, &mut success);
        // if success == 0 {
        // let mut v: Vec<u8> = Vec::with_capacity(2048);
        // let mut log_len = 0_i32;
        // gl::GetShaderInfoLog(
        //     geometry_shader,
        //     1024,
        //     &mut log_len,
        //     v.as_mut_ptr().cast(),
        // );
        // v.set_len(log_len.try_into().unwrap());
        // panic!("Geometry Compile Error: {}", String::from_utf8_lossy(&v));
        // }

        let mut shader_program : u32 = 0;

        // Compile shaders into program
        shader_program = gl::CreateProgram();
        assert_ne!(shader_program,0);
        gl::AttachShader(shader_program, vertex_shader);
        //gl::AttachShader(shader_program, geometry_shader);
        gl::AttachShader(shader_program, fragment_shader);
        gl::LinkProgram(shader_program);


        let mut success = 0;
        gl::GetProgramiv(shader_program, gl::LINK_STATUS, &mut success);
        if success == 0 {
          let mut v: Vec<u8> = Vec::with_capacity(1024);
          let mut log_len = 0_i32;
          gl::GetProgramInfoLog(
            shader_program,
            1024,
            &mut log_len,
            v.as_mut_ptr().cast(),
          );
          v.set_len(log_len.try_into().unwrap());
          panic!("Program Link Error: {}", String::from_utf8_lossy(&v));
        }


        gl::DeleteShader(vertex_shader);
        //gl::DeleteShader(geometry_shader);
        gl::DeleteShader(fragment_shader);


        shader_program


}





pub fn load_image_to_buffer( path : String ) -> (Vec<f32>, u32, u32) {


    let mut img = ImageReader::open(&path).unwrap().decode().unwrap();

    let img = img.flipv();
    let img = img.to_rgba32f();

    let width = img.width();
    let height = img.height();
    let pixels = img.to_vec();

    (pixels, width, height)

}



pub unsafe fn load_textures( texture_paths : Vec<String> ) -> Vec<u32> {


    let mut texture_ids: Vec<u32> = vec![0; texture_paths.len()]; 
    gl::GenTextures(texture_paths.len() as i32, texture_ids.as_mut_slice().as_mut_ptr());


    let mut i = 0;
    for texture_path in texture_paths{

        gl::BindTexture(gl::TEXTURE_2D, texture_ids[i]);

        // set the texture wrapping/filtering options (on the currently bound texture object)
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT as i32);	
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::REPEAT as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR_MIPMAP_LINEAR as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);

        let (pixels, width, height) = load_image_to_buffer(texture_path);



        gl::TexImage2D(gl::TEXTURE_2D,
            0,
            gl::RGBA as i32,
            width as i32,
            height as i32,
            0,
            gl::RGBA,
            gl::FLOAT,
            pixels.as_ptr() as *const _
        );

        gl::GenerateMipmap(gl::TEXTURE_2D);

        i += 1;
    }

    texture_ids



}


pub unsafe fn configure_light_program( shadowcast_shader_program : u32, vao : &mut [u32;4],vbo : &mut [u32;4], fbo : &mut [u32;4], perspective : [f32;2], RESOLUTION : [u32;2]){

    // Configure program for lightmap and Draw...
    gl::UseProgram(shadowcast_shader_program);
    gl::BindVertexArray(vao[1]);
    gl::BindBuffer(gl::ARRAY_BUFFER, vbo[1]);
    gl::BindFramebuffer(gl::FRAMEBUFFER, fbo[1]);
    gl::ClearColor(0.1, 0.1, 0.1, 1.0);
    gl::Clear(gl::DEPTH_BUFFER_BIT);
    gl::Clear(gl::COLOR_BUFFER_BIT);
    let lightmap_perspective_pos = gl::GetUniformLocation(shadowcast_shader_program, std::ffi::CString::new("perspective").expect("CString::new failed").as_ptr());
    gl::Uniform2f(lightmap_perspective_pos, perspective[0], perspective[1]);
    let lightmap_resolution_pos = gl::GetUniformLocation(shadowcast_shader_program, std::ffi::CString::new("window_resolution").expect("CString::new failed").as_ptr());
    gl::Uniform2f(lightmap_resolution_pos, RESOLUTION[0] as f32, RESOLUTION[1] as f32);
    gl::Enable(gl::BLEND);
    gl::BlendFunc(gl::SRC_ALPHA, gl::ONE);



}



