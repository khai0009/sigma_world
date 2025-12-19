pub mod math {
    use std::ops::{Add, Sub, Mul, Div};
    
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Vec2 {
        pub x: f64,
        pub y: f64,
    }
    
    impl Vec2 {
        pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
        pub const ONE: Vec2 = Vec2 { x: 1.0, y: 1.0 };
        pub const UP: Vec2 = Vec2 { x: 0.0, y: -1.0 };
        pub const DOWN: Vec2 = Vec2 { x: 0.0, y: 1.0 };
        pub const LEFT: Vec2 = Vec2 { x: -1.0, y: 0.0 };
        pub const RIGHT: Vec2 = Vec2 { x: 1.0, y: 0.0 };
        
        pub fn new(x: f64, y: f64) -> Self {
            Self { x, y }
        }
        
        pub fn length(&self) -> f64 {
            (self.x * self.x + self.y * self.y).sqrt()
        }
        
        pub fn length_squared(&self) -> f64 {
            self.x * self.x + self.y * self.y
        }
        
        pub fn normalize(&self) -> Self {
            let len = self.length();
            if len > 1e-8 {
                Self { x: self.x / len, y: self.y / len }
            } else {
                Vec2::ZERO
            }
        }
        
        pub fn dot(&self, other: Vec2) -> f64 {
            self.x * other.x + self.y * other.y
        }
        
        pub fn cross(&self, other: Vec2) -> f64 {
            self.x * other.y - self.y * other.x
        }
        
        pub fn distance(&self, other: Vec2) -> f64 {
            (*self - other).length()
        }
        
        pub fn lerp(&self, other: Vec2, t: f64) -> Vec2 {
            *self + (other - *self) * t
        }
        
        pub fn clamp(&self, min: Vec2, max: Vec2) -> Vec2 {
            Vec2 {
                x: self.x.clamp(min.x, max.x),
                y: self.y.clamp(min.y, max.y),
            }
        }
    }
    
    impl Add for Vec2 {
        type Output = Vec2;
        fn add(self, rhs: Vec2) -> Vec2 {
            Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
        }
    }
    
    impl Sub for Vec2 {
        type Output = Vec2;
        fn sub(self, rhs: Vec2) -> Vec2 {
            Vec2 { x: self.x - rhs.x, y: self.y - rhs.y }
        }
    }
    
    impl Mul<f64> for Vec2 {
        type Output = Vec2;
        fn mul(self, rhs: f64) -> Vec2 {
            Vec2 { x: self.x * rhs, y: self.y * rhs }
        }
    }
    
    impl Div<f64> for Vec2 {
        type Output = Vec2;
        fn div(self, rhs: f64) -> Vec2 {
            Vec2 { x: self.x / rhs, y: self.y / rhs }
        }
    }
}
