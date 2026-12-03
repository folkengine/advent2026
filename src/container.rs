use std::iter::Product;
use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Container {
    pub id: usize,
}

impl From<usize> for Container {
    fn from(value: usize) -> Self {
        Self { id: value }
    }
}

impl Mul for Container {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let product = self.id * rhs.id;
        Self { id: product }
    }
}

impl Product<Self> for Container {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(1.into(), |acc, item| acc * item)
    }
}

#[cfg(test)]
mod processor_tests {
    use super::*;

    #[test]
    fn contrainer_from_usize() {
        let container = Container::from(1);

        assert_eq!(container, Container { id: 1 });
    }
}
