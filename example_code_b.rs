struct Point2 {
    x: f32,
    y: f32,
}

impl Point2 {
    // Calculate the distance
    fn calc(&self, other: &Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

fn main() {
    let p = Point2 { x: 4.0, y: 3.0 };

    println!("Calc: {:.2}", p.calc(&Point2 { x: 2.0, y: 2.0 }));
}
