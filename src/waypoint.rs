use std::fmt::{Display, Formatter};

pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    #[must_use]
    pub fn distance(&self, _next: Waypoint) -> u32 {
        match self {
            Waypoint::Red => 1,
            Waypoint::Orange => 2,
            Waypoint::Yellow => 3,
            Waypoint::Green => 4,
            Waypoint::Blue => 5,
            Waypoint::Violet => 6,
        }
    }
}

impl Display for Waypoint {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Waypoint::Red => write!(f, "Red"),
            Waypoint::Orange => write!(f, "Orange"),
            Waypoint::Yellow => write!(f, "Yellow"),
            Waypoint::Green => write!(f, "Green"),
            Waypoint::Blue => write!(f, "Blue"),
            Waypoint::Violet => write!(f, "Violet"),
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(()),
        }
    }
}
