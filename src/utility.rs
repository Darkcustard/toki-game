use super::object;



enum IntersectionResult {

    Invalid,
    Valid(object::Vec2),

}


fn find_segment_intersection ( edge_one : object::Edge, edge_two : object::Edge) -> IntersectionResult {

    let (x1, y1) = (edge_one.start.x, edge_one.start.y);
    let (x2, y2) = (edge_one.end.x, edge_one.end.y);
    let (x3, y3) = (edge_two.start.x, edge_two.start.y);
    let (x4, y4) = (edge_two.end.x, edge_two.end.y);

    let denominator = (y4-y3)*(x2-x1)-(x4-x3)*(y2-y1);

    if denominator == 0.0 {
        IntersectionResult::Valid(edge_two.start)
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