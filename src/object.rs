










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

        let hoffset: f32 = self.width as f32 / resolution[0] as f32;
        let voffset: f32 = self.height as f32 / resolution[1] as f32;

        let left: f32 = self.left / resolution[0] as f32;
        let bottom: f32 = self.bottom / resolution[1] as f32;
        let color: [f32;4] = [1.0, 0.0, 0.0, 1.0];
        //bl tl br tr
        //(0, 0.0, 0.0, 0.0, 0.0)
        let buffer_data: [f32;36] = [

                left, bottom, self.depth, 0.0, 0.0, color[0], color[1], color[2], color[3],
                left, bottom + voffset, self.depth, 0.0, 1.0, color[0], color[1], color[2], color[3],
                left + hoffset, bottom, self.depth, 1.0, 0.0, color[0], color[1], color[2], color[3],
                left + hoffset, bottom + voffset, self.depth, 1.0, 1.0, color[0], color[1], color[2], color[3],

        ];

        (self.texture_id, buffer_data)




    }
}

