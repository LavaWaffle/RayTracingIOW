use std::cmp::max;
use crate::utils::{INFINITY, NEG_INFINITY};

pub struct Interval {
    pub min: f64,
    pub max: f64,
}

impl Interval {
    pub fn new_default() -> Interval {
        Self::EMPTY
    }
    pub fn new(min: f64, max: f64) -> Interval {
        Interval { min, max }
    }
    pub fn size(&self) -> f64 {
        self.max - self.min
    }

    pub fn contains(&self, x: f64) -> bool {
        self.min <= x && x <= self.max
    }

    pub fn surrounds(&self, x: f64) -> bool {
        self.min < x && x < self.max
    }

    pub fn clamp(&self, x: f64) -> f64 {
        if x < self.min { return self.min; }
        if x > self.max { return self.max; }
        x
    }

    pub const EMPTY: Self = Interval {
        min: INFINITY,
        max: NEG_INFINITY
    };

    pub const UNIVERSE: Self = Interval {
        min: NEG_INFINITY,
        max: INFINITY,
    };
}

impl Default for Interval {
    fn default() -> Self {
        Self::EMPTY
    }
}