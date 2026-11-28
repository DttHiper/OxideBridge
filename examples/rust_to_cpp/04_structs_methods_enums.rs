enum Direction {
    North,
    East,
    South,
    West,
}

enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Triangle(f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rect(w, h) => w * h,
            Shape::Triangle(b, h) => 0.5 * b * h,
        }
    }
}

struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn distance_to(&self, other: &Point) -> f64 {
        let dx: f64 = self.x - other.x;
        let dy: f64 = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

struct Rectangle {
    origin: Point,
    width: f64,
    height: f64,
}

impl Rectangle {
    fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            origin: Point::new(x, y),
            width,
            height,
        }
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }
}

fn dir_name(d: Direction) -> String {
    match d {
        Direction::North => return String::from("North"),
        Direction::East => return String::from("East"),
        Direction::South => return String::from("South"),
        Direction::West => return String::from("West"),
    }
}

fn main() {
    let p1: Point = Point::new(0.0, 0.0);
    let p2: Point = Point::new(3.0, 4.0);
    println!("dist = {:.2}", p1.distance_to(&p2));

    let mut rect: Rectangle = Rectangle::new(1.0, 2.0, 4.0, 5.0);
    println!("rect area = {:.2} at ({:.1}, {:.1})", rect.area(), rect.origin.x, rect.origin.y);
    rect.scale(1.5);
    println!("scaled rect area = {:.2}", rect.area());

    let shapes: Vec<Shape> = vec![
        Shape::Circle(2.0),
        Shape::Rect(3.0, 4.0),
        Shape::Triangle(6.0, 5.0),
    ];
    for s in &shapes {
        println!("shape area = {:.2}", s.area());
    }

    println!("dir = {}", dir_name(Direction::East));
}
