
use super::utility as util;
use std::time::{SystemTime, UNIX_EPOCH};


pub struct Clock {

    pub tick : u64,
    time_at_last_tick : u128,

}

impl Clock{

    pub fn new () -> Clock {

        Clock { tick : 0, time_at_last_tick : SystemTime::now().duration_since(UNIX_EPOCH).expect("Error Processing Time").as_millis()}
    
    } 

    pub fn update ( &mut self ) -> f64 {
        
        let current = SystemTime::now().duration_since(UNIX_EPOCH).expect("Error Processing Time").as_millis();
        let dt = ( current - self.time_at_last_tick ) as f64 / 1000.0;
        self.tick += 1;
        self.time_at_last_tick = current;

        dt
        
    }


}




pub struct TextureRenderData {

    pub texture_id : u32,
    pub vertex_data : [f32; 18],
    pub texture_data : [f32; 12],

}

impl TextureRenderData {

    pub fn new ( texture_id : u32, vertex_data : [f32; 18], texture_data : [f32;12] ) -> TextureRenderData {
        TextureRenderData { texture_id: texture_id, vertex_data: vertex_data, texture_data : texture_data }
    }


}




pub struct TextureRenderer {

    pub targets : Vec<TextureRenderData>, 
    pub perspective : [f32;2],

}

impl TextureRenderer {

    pub fn new () -> TextureRenderer {
        TextureRenderer { targets : Vec::new(), perspective : [0.0, 0.0]}
    }

    fn get_transformed_vertex_data (&self, vertex_data : [f32;18]) -> [f32;18] {

        let vertex_count = vertex_data.len() / 3;
        let mut new_vertex_data: [f32;18] = [0.0;18];

        for x in 0..vertex_count {

            let starting_index = x * 3;
            new_vertex_data[starting_index] = vertex_data[starting_index] - self.perspective[0];
            new_vertex_data[starting_index + 1] = vertex_data[starting_index + 1] - self.perspective[1];
            new_vertex_data[starting_index + 2] = vertex_data[starting_index + 2];

        }

        new_vertex_data
        

    }

    fn splice_vertex_texture_data( &self, vertex_data : [f32;18], texture_data : [f32;12]) -> Vec<f32>{

        let mut spliced_data : Vec<f32> = Vec::new();


        for x in 0..texture_data.len()/2{

            let vertex_index = x*3;
            let texture_index = x*2;

            // Vertex_data
            spliced_data.push(vertex_data[vertex_index]);
            spliced_data.push(vertex_data[vertex_index+1]);
            spliced_data.push(vertex_data[vertex_index+2]);

            // Texture_data
            spliced_data.push(texture_data[texture_index]);
            spliced_data.push(texture_data[texture_index+1]);
        }



        spliced_data
    }

    pub fn get_render_data( &self ) -> Vec<(u32, Vec<f32>)> {
        
        let mut data : Vec<(u32, Vec<f32>)> = Vec::new();

        for target in &self.targets{

            // Check a matching texture group exists
            let mut sorted = false;
            let id = target.texture_id;


            let data_length = data.len();

            // Iterate over groups and append if texture group found
            for group_index in 0..data_length {

                let group_id = data[group_index].0; 
                let group_data = &mut data[group_index].1;



                if (group_id == id) {
                    group_data.extend(self.splice_vertex_texture_data(self.get_transformed_vertex_data(target.vertex_data),target.texture_data));
                    sorted = true;
                }

            }


            // if Texture group not found, create a new one...
            if !sorted {

                let mut group_data : Vec<f32> = Vec::new();
                group_data.extend(self.splice_vertex_texture_data(self.get_transformed_vertex_data(target.vertex_data),target.texture_data));
                let group_id = target.texture_id;

                data.push((group_id, group_data));

            }



        }

        data

    }

    pub fn clear(&mut self) {
        self.targets = Vec::new();
    }

}





pub struct DefaultTile {

    texture_id : u32,
    
    pub left : f32,
    pub bottom : f32,
    width : u32,
    height : u32,
    depth : f32,

}

impl DefaultTile {

    pub fn new ( uTextureID : u32, fLeft : f32, fBottom : f32, uWidth : u32, uHeight : u32, fDepth : f32 ) -> DefaultTile {
        DefaultTile { texture_id : uTextureID, left : fLeft, bottom : fBottom, width : uWidth, height : uHeight, depth : fDepth }
    }


    pub fn get_drawdata( &self, resolution : [u32;2] ) -> TextureRenderData {

        let hoffset: f32 = self.width as f32 / (resolution[0] as f32/2.0);
        let voffset: f32 = self.height as f32 / (resolution[1] as f32/2.0);

        let left: f32 = self.left / (resolution[0] as f32/2.0);
        let bottom: f32 = self.bottom / (resolution[1] as f32/2.0);

        let bl = [left, bottom];
        let tl = [left, bottom + voffset];
        let br = [left + hoffset, bottom];
        let tr = [left + hoffset, bottom + voffset];

        // BL TL BR
        // BR TL TR

        let vertex_data: [f32;18] = [

                // Triangle 1
                bl[0], bl[1], self.depth,
                tl[0], tl[1], self.depth,
                br[0], br[1], self.depth,

                // Triangle 2
                br[0], br[1], self.depth,
                tl[0], tl[1], self.depth,
                tr[0], tr[1], self.depth,

        ];

        let texture_data: [f32;12] = [

                0.0, 0.0,
                0.0, 1.0,
                1.0, 0.0,

                1.0, 0.0,
                0.0, 1.0,
                1.0, 1.0,

        ];

        let data = TextureRenderData::new(self.texture_id, vertex_data, texture_data);
        data



    }
}

