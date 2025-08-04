#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

// A simple Segment struct
#[derive(Debug, Copy, Clone)]
pub struct Segment {
    pub p1: Point,
    pub p2: Point,
}

// Enum to represent the orientation of an ordered triplet (p, q, r)
#[derive(Debug, PartialEq)]
pub enum Orientation {
    Collinear,
    Clockwise,
    CounterClockwise,
}

// Function to find the orientation.
// Returns:
// - Orientation::Collinear --> p, q and r are collinear
// - Orientation::Clockwise --> Clockwise
// - Orientation::CounterClockwise --> Counter-Clockwise
pub fn orientation(p: Point, q: Point, r: Point) -> Orientation {
    let val = (q.y - p.y) * (r.x - q.x) - (q.x - p.x) * (r.y - q.y);

    if val.abs() < 1e-7 { // Using epsilon for float comparison
        Orientation::Collinear
    } else if val > 0.0 {
        Orientation::Clockwise // In a coordinate system with Y pointing down, this is clockwise
    } else {
        Orientation::CounterClockwise
    }
}

impl Segment {
    // Check if this segment intersects with another segment.
    pub fn intersects(&self, other: &Segment) -> bool {
        let o1 = orientation(self.p1, self.p2, other.p1);
        let o2 = orientation(self.p1, self.p2, other.p2);
        let o3 = orientation(other.p1, other.p2, self.p1);
        let o4 = orientation(other.p1, other.p2, self.p2);

        // General case: The segments cross each other
        if o1 != o2 && o3 != o4 {
            return true;
        }

        // Special Cases for collinear points
        // o1, o2, o3, o4 are all collinear and the segments overlap.
        if o1 == Orientation::Collinear && on_segment(self.p1, other.p1, self.p2) { return true; }
        if o2 == Orientation::Collinear && on_segment(self.p1, other.p2, self.p2) { return true; }
        if o3 == Orientation::Collinear && on_segment(other.p1, self.p1, other.p2) { return true; }
        if o4 == Orientation::Collinear && on_segment(other.p1, self.p2, other.p2) { return true; }

        false
    }
}

// Given three collinear points p, q, r, the function checks if point q lies on segment 'pr'
fn on_segment(p: Point, q: Point, r: Point) -> bool {
    q.x <= p.x.max(r.x) && q.x >= p.x.min(r.x) &&
    q.y <= p.y.max(r.y) && q.y >= p.y.min(r.y)
}