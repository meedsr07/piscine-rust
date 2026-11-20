
#[derive(Debug, Clone, Copy)]
pub struct Point(pub f64 , pub f64);

impl Point {
    pub fn distance(&self , point : Point) -> f64 {
        let x1 = &self.0 ;
        let y1 = &self.1;
        let x2 = &point.0 ;
        let y2 = &point.1 ;

        ((x1 - x2).powi(2) + (y2 -y1).powi(2)).sqrt()
    }
}


#[derive(Debug, Clone, Copy)]
pub struct Circle {
	pub center : Point ,
	pub radius : f64 ,
}

impl Circle {
    pub fn new(x : f64 , y : f64 , r: f64) -> Self {
        Self {
            center : Point(x , y) ,
            radius : r 
        }
    }
    // circle1 = Circle { center: Point(80.0, 115.0), radius: 30.0 } diameter = 60
    pub fn diameter(&self) -> f64 {
        2.0 * &self.radius
    }
   // circle = Circle { center: Point(500.0, 500.0), radius: 150.0 } area = 70685.83470577035
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * (&self.radius).powi(2)
    }

    pub fn intersect(&self , circle : Circle) ->   bool {
        let d = self.center.distance(circle.center);
        let tr = self.radius + circle.radius;
        let tr2 = self.radius - circle.radius;

        if d <= tr && d>= tr2.abs() {
            return true;
        }
        false

    }
}
