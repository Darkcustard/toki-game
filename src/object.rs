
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


    pub fn get_draw( &self, resolution : [u32;2], perspective : [f32; 2] ) -> (u32, [f32; 36]) {

        let hoffset: f32 = self.width as f32 / (resolution[0] as f32/2.0);
        let voffset: f32 = self.height as f32 / (resolution[1] as f32/2.0);

        let left: f32 = self.left / (resolution[0] as f32/2.0);
        let bottom: f32 = self.bottom / (resolution[1] as f32/2.0);

        let bl = [left, bottom];
        let tl = [left, bottom + voffset];
        let br = [left + hoffset, bottom];
        let tr = [left + hoffset, bottom + voffset];

        let brightness = 1.0;
        let hue = [1.0, 0.95, 0.8, 1.0];

        let mult1 = brightness - util::get_distance(bl, perspective);
        let mult2 = brightness - util::get_distance(tl, perspective);
        let mult3 = brightness - util::get_distance(br, perspective);
        let mult4 = brightness - util::get_distance(tr, perspective);

        

        let color1: [f32;4] = util::mult_color_f32(hue, mult1);
        let color2: [f32;4] = util::mult_color_f32(hue, mult2);
        let color3: [f32;4] = util::mult_color_f32(hue, mult3);
        let color4: [f32;4] = util::mult_color_f32(hue, mult4);

        //bl tl br tr
        //(0, 0.0, 0.0, 0.0, 0.0)
        let buffer_data: [f32;36] = [

                bl[0], bl[1], self.depth, 0.0, 0.0, color1[0], color1[1], color1[2], color1[3],
                tl[0], tl[1], self.depth, 0.0, 1.0, color2[0], color2[1], color2[2], color2[3],
                br[0], br[1], self.depth, 1.0, 0.0, color3[0], color3[1], color3[2], color3[3],
                tr[0], tr[1], self.depth, 1.0, 1.0, color4[0], color4[1], color4[2], color4[3],

        ];

        (self.texture_id, buffer_data)




    }
}

