use super::object;



pub enum IntersectionResult {

    Invalid,
    Valid(object::Vec2),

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