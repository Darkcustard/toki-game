
pub fn get_distance ( a : [f32;2], b : [f32;2]) -> f32{
    ( (a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) ).powf(0.5)
}

pub fn mult_color_f32 ( a : [f32;4], b : f32) -> [f32;4] {
    [a[0]*b, a[1]*b, a[2]*b, a[3]*b]
}