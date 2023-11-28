pub use gl;
pub use sdl2::{self, video::Window, Sdl, VideoSubsystem};
use colored::Colorize;


pub fn create_window( sdl_context: Sdl, video_subsys : &VideoSubsystem, title: &str, resolution : [u32;2]) -> Window {

    let window = video_subsys.window(title, resolution[0], resolution[1])
        .position_centered()
        //.fullscreen()
        .opengl()
        .build()
        .expect("Failed To Create Window");  

    window 

}

pub fn load_shader( shader_name : String ) -> String {

    let shaderfile = std::fs::read_to_string("src/shader/".to_owned()+&shader_name+".vert").expect("Failed to read vertex shader.");
    shaderfile
}


pub unsafe fn init_tex_vertattribs( ) {

    // X Y Z
    // TEXTURE X & Y
    // R G B A

    gl::VertexAttribPointer(
        0, 
        3,
        gl::FLOAT,
        gl::FALSE,
        (9*std::mem::size_of::<f32>()) as i32,
        0 as *const _,

    );

    gl::EnableVertexAttribArray(0);


    gl::VertexAttribPointer(
        1, 
        2,
        gl::FLOAT,
        gl::FALSE,
        (9*std::mem::size_of::<f32>()) as i32,
        (3*std::mem::size_of::<f32>()) as *const _,

    );


    gl::EnableVertexAttribArray(1);


    gl::VertexAttribPointer(
        2, 
        4,
        gl::FLOAT,
        gl::FALSE,
        (9*std::mem::size_of::<f32>()) as i32,
        (5*std::mem::size_of::<f32>()) as *const _,

    );

   

    gl::EnableVertexAttribArray(2);


}

pub unsafe fn init_vbo_array() -> [u32;4]{
    
    let mut vbos: [u32;4] = [0,0,0,0];
    gl::GenBuffers(4, vbos.as_mut_ptr());
    gl::BindBuffer(gl::ARRAY_BUFFER, vbos[0]);

    vbos
    
    

}


pub unsafe fn create_shader_program( vertex_shader_source : String, fragment_shader_source : String, geometry_shader_source : String ) -> u32 {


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


