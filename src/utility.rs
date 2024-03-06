

use super::object;
use super::enums::IntersectionResult;



pub fn get_mouse_buttons( event_pump: &super::render::sdl2::EventPump) -> (bool, bool, bool){
    let mouse_state = sdl2::mouse::MouseState::new(event_pump);
    (mouse_state.left(), mouse_state.middle(), mouse_state.right())
}

pub fn get_mouse_position( event_pump : &super::render::sdl2::EventPump, resolution : &[u32;2] ) -> object::Vec2{
    
    let mouse_state = sdl2::mouse::MouseState::new(event_pump);
    let mouse_coords = object::Vec2::new(mouse_state.x() as f32, mouse_state.y() as f32);
    let shift = object::Vec2::new(resolution[0] as f32, resolution[1] as f32).mult(0.5);
    
    mouse_coords.minus(&shift).div_vec2(&object::Vec2::new(resolution[1] as f32, -1.0*resolution[1] as f32).mult(0.5))
}



pub fn solve_quadratic( a : f32, b : f32, c : f32) -> object::Vec2{

    let discriminant_sqrt = (b.powi(2) - 4.0 * a * c).sqrt();
    let x1 = (-b + discriminant_sqrt) / (2.0 * a);
    let x2 = (-b - discriminant_sqrt) / (2.0 * a);

    object::Vec2::new(x1, x2)

}



pub fn find_segment_intersection ( edge_one : &object::Edge, edge_two : &object::Edge) -> IntersectionResult {

    let (x1, y1) = (edge_one.start.x, edge_one.start.y);
    let (x2, y2) = (edge_one.end.x, edge_one.end.y);
    let (x3, y3) = (edge_two.start.x, edge_two.start.y);
    let (x4, y4) = (edge_two.end.x, edge_two.end.y);

    let denominator = (y4-y3)*(x2-x1)-(x4-x3)*(y2-y1);

    if denominator == 0.0 {
        IntersectionResult::Invalid
    }

    else{

        let ua = ((x4 - x3) * (y1 - y3) - (y4 - y3) * (x1 - x3)) / denominator;
        let ub = ((x2 - x1) * (y1 - y3) - (y2 - y1) * (x1 - x3)) / denominator;

        if 0.0 <= ua && ua <= 1.0 && 0.0 <= ub && ub <= 1.0 {
            let intersection = object::Vec2::new(x1+ua*(x2-x1), y1+ua*(y2-y1));
            IntersectionResult::Valid(intersection)
        }
        else{
            IntersectionResult::Invalid
        }

    }

}


// Assumes vector non-zero-length
pub fn min_value_index_vecf32( vector : &Vec<f32> ) -> usize{

    let mut min = vector[0];
    let mut min_index = 0;

    for i in 0..vector.len(){

        let value = vector[i];
        if value < min{
            min = value;
            min_index = i;
        }
    }

    min_index

}



pub fn check_grid_segment_circle_collision( center : &object::Vec2, radius : f32, segment : &object::Edge ) -> bool {


    let midpoint = segment.get_midpoint();
    let half_length = segment.get_length() / 2.0;
    let dx = segment.start.x - segment.end.x;
    let a = center.x;
    let b = center.y;

    // Horizontal
    if dx != 0.0{

        let y = segment.start.y;
        let delta = 4.0*a.powi(2) -4.0*(a.powi(2) + y.powi(2) -2.0*b*y + b.powi(2) - radius.powi(2));

        // No possible intersection
        if delta < 0.0{
            false
        }

        // Possible intersection
        else{
            let intersection_x_values = solve_quadratic(1.0, -2.0*a, a.powi(2) + y.powi(2) -2.0*b*y + b.powi(2) - radius.powi(2));

            // Distance Check
            if (intersection_x_values.x - midpoint.x).abs() < half_length || (intersection_x_values.y - midpoint.x).abs() < half_length{
                
                true
                
            }
            else{
                false
            }
            
        }

    } 

    // Vertical
    else{

        let x = segment.start.x;
        let delta = 4.0*b.powi(2) -4.0*(a.powi(2) + x.powi(2) -2.0*a*x + b.powi(2) - radius.powi(2));

        // No possible intersection
        if delta < 0.0{
            false
        }

        // Possible intersection
        else{
            let intersection_y_values = solve_quadratic(1.0, -2.0*b, a.powi(2) + x.powi(2) -2.0*a*x + b.powi(2) - radius.powi(2));

            // Distance Check
            if (intersection_y_values.x - midpoint.y).abs() < half_length || (intersection_y_values.y - midpoint.y).abs() < half_length{
                true
            }
            else{
                false
            }
        }

    }



}