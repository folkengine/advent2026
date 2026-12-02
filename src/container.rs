#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Container {
    pub id: usize,
}

impl From<usize> for Container {
    fn from(value: usize) -> Self {
        Self { id: value }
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
