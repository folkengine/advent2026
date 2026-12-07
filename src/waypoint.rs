use std::fmt::{Display, Formatter};

pub enum Waypoint {
    red,
    orange,
    yellow,
    green,
    blue,
    violet,
}

impl Waypoint {
    pub fn distance(&self, next: Waypoint) -> u32 {
        match self {
            Waypoint::red => 1,
            Waypoint::orange => 2,
            Waypoint::yellow => 3,
            Waypoint::green => 4,
            Waypoint::blue => 5,
            Waypoint::violet => 6,
        }
    }
}

impl Display for Waypoint {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Waypoint::red => write!(f, "red"),
            Waypoint::orange => write!(f, "orange"),
            Waypoint::yellow => write!(f, "yellow"),
            Waypoint::green => write!(f, "green"),
            Waypoint::blue => write!(f, "blue"),
            Waypoint::violet => write!(f, "violet"),
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::red),
            'o' => Ok(Waypoint::orange),
            'y' => Ok(Waypoint::yellow),
            'g' => Ok(Waypoint::green),
            'b' => Ok(Waypoint::blue),
            'v' => Ok(Waypoint::violet),
            _ => Err(()),
        }
    }
}