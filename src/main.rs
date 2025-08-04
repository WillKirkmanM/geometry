use minifb::{Key, Window, WindowOptions};
use rand::Rng;

mod primitives;
use primitives::{orientation, Point, Segment, Orientation};

mod drawing;
use drawing::{Painter, BLACK, BLUE, GREEN, RED, WHITE, YELLOW};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;
const NUM_POINTS: usize = 50;
const NUM_SEGMENTS: usize = 15;

enum DemoState {
    ConvexHull,
    Intersection,
    PointInPolygon,
}

fn main() {
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

    let mut window = Window::new(
        "Computational Geometry Examples",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });

    window.set_target_fps(60);

    let mut rng = rand::rng();
    let mut state = DemoState::ConvexHull;

    // --- State for Demos ---
    let mut points: Vec<Point> = generate_random_points(&mut rng, NUM_POINTS);
    let mut segments: Vec<Segment> = generate_random_segments(&mut rng, NUM_SEGMENTS);
    // A fixed polygon for the Point-in-Polygon test
    let polygon = vec![
        Point { x: 100.0, y: 100.0 }, Point { x: 200.0, y: 500.0 },
        Point { x: 450.0, y: 450.0 }, Point { x: 600.0, y: 400.0 },
        Point { x: 700.0, y: 200.0 }, Point { x: 400.0, y: 150.0 },
        Point { x: 250.0, y: 250.0 },
    ];


    println!("--------------------------------------------------");
    println!("Controls:");
    println!("  1: Convex Hull Demo (Graham Scan)");
    println!("  2: Line Intersection Demo");
    println!("  3: Point in Polygon Demo (Use Mouse)");
    println!("  R: Regenerate random points/segments");
    println!("  Q or ESC: Quit");
    println!("--------------------------------------------------");


    while window.is_open() && !window.is_key_down(Key::Escape) && !window.is_key_down(Key::Q) {
        // --- Input Handling ---
        if window.is_key_pressed(Key::Key1, minifb::KeyRepeat::No) { state = DemoState::ConvexHull; }
        if window.is_key_pressed(Key::Key2, minifb::KeyRepeat::No) { state = DemoState::Intersection; }
        if window.is_key_pressed(Key::Key3, minifb::KeyRepeat::No) { state = DemoState::PointInPolygon; }
        if window.is_key_pressed(Key::R, minifb::KeyRepeat::No) {
            points = generate_random_points(&mut rng, NUM_POINTS);
            segments = generate_random_segments(&mut rng, NUM_SEGMENTS);
        }

        let mut painter = Painter::new(&mut buffer, WIDTH, HEIGHT);
        painter.clear(BLACK);

        // --- Logic and Drawing based on State ---
        match state {
            DemoState::ConvexHull => {
                // Algorithm: Graham Scan
                if let Some(hull) = graham_scan(&points) {
                    // Draw all points
                    for p in &points {
                        painter.draw_point(*p, WHITE);
                    }
                    // Draw the convex hull
                    for i in 0..hull.len() {
                        let p1 = hull[i];
                        let p2 = hull[(i + 1) % hull.len()];
                        painter.draw_line(p1, p2, GREEN);
                    }
                    // Highlight hull vertices
                    for p in &hull {
                        painter.draw_point(*p, GREEN);
                    }
                }
            }
            DemoState::Intersection => {
                // Algorithm: Brute-force O(n^2) check
                let mut intersections = Vec::new();
                for i in 0..segments.len() {
                    for j in (i + 1)..segments.len() {
                        if segments[i].intersects(&segments[j]) {
                            intersections.push((i, j));
                        }
                    }
                }

                // Draw all segments
                for (i, seg) in segments.iter().enumerate() {
                    let is_intersecting = intersections.iter().any(|&(a, b)| a == i || b == i);
                    let color = if is_intersecting { RED } else { BLUE };
                    painter.draw_line(seg.p1, seg.p2, color);
                }
            }
            DemoState::PointInPolygon => {
                // Algorithm: Ray Casting
                if let Some((mx, my)) = window.get_mouse_pos(minifb::MouseMode::Clamp) {
                    let test_point = Point { x: mx, y: my };
                    
                    let is_inside = point_in_polygon(test_point, &polygon);
                    let point_color = if is_inside { YELLOW } else { RED };

                    // Draw the polygon
                    for i in 0..polygon.len() {
                        let p1 = polygon[i];
                        let p2 = polygon[(i + 1) % polygon.len()];
                        painter.draw_line(p1, p2, BLUE);
                    }
                    // Draw the test point (mouse cursor)
                    painter.draw_point(test_point, point_color);
                }
            }
        }

        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}

// --- Helper functions for generating random data ---
fn generate_random_points(rng: &mut impl Rng, count: usize) -> Vec<Point> {
    (0..count)
        .map(|_| Point {
            x: rng.random_range(50.0..WIDTH as f32 - 50.0),
            y: rng.random_range(50.0..HEIGHT as f32 - 50.0),
        })
        .collect()
}

fn generate_random_segments(rng: &mut impl Rng, count: usize) -> Vec<Segment> {
    (0..count)
        .map(|_| Segment {
            p1: Point {
                x: rng.random_range(20.0..WIDTH as f32 - 20.0),
                y: rng.random_range(20.0..HEIGHT as f32 - 20.0),
            },
            p2: Point {
                x: rng.random_range(20.0..WIDTH as f32 - 20.0),
                y: rng.random_range(20.0..HEIGHT as f32 - 20.0),
            },
        })
        .collect()
}

// --- ALGORITHMS ---

/// **Graham Scan Algorithm for Convex Hull**
/// Complexity: O(n log n) due to sorting.
fn graham_scan(points: &[Point]) -> Option<Vec<Point>> {
    if points.len() < 3 { return None; }

    // 1. Find the point with the lowest y-coordinate (and leftmost in case of a tie).
    // This will be our pivot and the first point in the hull.
    let mut pivot_idx = 0;
    for i in 1..points.len() {
        if points[i].y < points[pivot_idx].y || (points[i].y == points[pivot_idx].y && points[i].x < points[pivot_idx].x) {
            pivot_idx = i;
        }
    }
    let mut sorted_points = points.to_vec();
    sorted_points.swap(0, pivot_idx);
    let pivot = sorted_points[0];

    // 2. Sort the other points by polar angle with respect to the pivot.
    // We use the `orientation` function (via cross-product) to sort without calculating angles.
    sorted_points[1..].sort_unstable_by(|a, b| {
        let o = orientation(pivot, *a, *b);
        if o == Orientation::Collinear {
            // If collinear, sort by distance to pivot
            let d1 = (pivot.x - a.x).powi(2) + (pivot.y - a.y).powi(2);
            let d2 = (pivot.x - b.x).powi(2) + (pivot.y - b.y).powi(2);
            d1.partial_cmp(&d2).unwrap()
        } else if o == Orientation::CounterClockwise {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    });

    // 3. Build the hull.
    let mut hull = vec![sorted_points[0], sorted_points[1]];
    for i in 2..sorted_points.len() {
        while hull.len() >= 2 && orientation(hull[hull.len() - 2], hull[hull.len() - 1], sorted_points[i]) != Orientation::CounterClockwise {
            hull.pop();
        }
        hull.push(sorted_points[i]);
    }
    Some(hull)
}

/// **Point in Polygon - Ray Casting Algorithm**
/// Complexity: O(n) where n is the number of vertices in the polygon.
fn point_in_polygon(point: Point, polygon: &[Point]) -> bool {
    let mut intersections = 0;
    let n = polygon.len();
    for i in 0..n {
        let p1 = polygon[i];
        let p2 = polygon[(i + 1) % n];

        // Check if the point is on a vertex
        if point == p1 { return true; }

        // The ray is cast horizontally to the right (positive x direction)
        // Check if the edge crosses the horizontal line at point.y
        if (p1.y > point.y) != (p2.y > point.y) {
            // Calculate the x-intersection of the edge with the ray
            let at_x = (p2.x - p1.x) * (point.y - p1.y) / (p2.y - p1.y) + p1.x;
            // If the intersection point is to the right of our test point, we count it
            if at_x > point.x {
                intersections += 1;
            }
        }
    }
    // Odd number of intersections means the point is inside.
    intersections % 2 == 1
}