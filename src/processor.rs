use crate::container::Container;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Processor(HashMap<Container, usize>);

impl Processor {
    pub fn add(&mut self, container: Container) {
        *self.0.entry(container).or_insert(0) += 1;
    }

    #[must_use]
    pub fn sorted_v(self) -> Vec<Container> {
        let mut sorted: Vec<_> = self.0.into_iter().collect();
        sorted.sort_by_key(|(_, count)| *count);
        sorted.into_iter().map(|(container, _)| container).collect()
    }

    #[must_use]
    pub fn top_x(&self, x: usize) -> Vec<Container> {
        let mut sorted: Vec<_> = self.0.iter().collect();
        sorted.sort_by_key(|(_, count)| *count);
        sorted
            .into_iter()
            .rev()
            .take(x)
            .map(|(container, _)| *container)
            .collect()
    }

    #[must_use]
    pub fn top_x_times(&self, x: usize) -> usize {
        let top_x = self.top_x(x);
        let container: Container = top_x.into_iter().product();
        container.id
    }

    #[must_use]
    pub fn bottom_x(&self, x: usize) -> Vec<Container> {
        let mut sorted: Vec<_> = self.0.iter().collect();
        sorted.sort_by_key(|(_, count)| *count);
        sorted
            .into_iter()
            .take(x)
            .map(|(container, _)| *container)
            .collect()
    }

    #[must_use]
    pub fn bottom_x_times(&self, x: usize) -> usize {
        let top_x = self.bottom_x(x);
        let container: Container = top_x.into_iter().product();
        container.id
    }
}

impl From<&[usize]> for Processor {
    fn from(value: &[usize]) -> Self {
        value.iter().map(|&id| Container::from(id)).collect()
    }
}

impl FromIterator<Container> for Processor {
    fn from_iter<T: IntoIterator<Item = Container>>(iter: T) -> Self {
        let mut processor = Self::default();
        for container in iter {
            processor.add(container);
        }
        processor
    }
}

#[cfg(test)]
mod processor_tests {
    use super::*;

    #[test]
    fn sorted_v() {
        let containers = [1, 1, 2];
        let containers_slice: &[usize] = &containers;

        let processor = Processor::from(containers_slice);

        let sorted = processor.sorted_v();
        assert_eq!(sorted, vec![Container::from(2), Container::from(1)]);
    }

    #[test]
    fn add() {
        let mut processor = Processor::default();
        let container = Container::from(1);

        processor.add(container);
        processor.add(container);

        assert!(processor.0.contains_key(&container));
        assert_eq!(processor.0[&container], 2);
    }

    #[test]
    fn from_slice() {
        let containers = [1, 1, 2];
        let containers_slice: &[usize] = &containers;

        let processor = Processor::from(containers_slice);

        assert!(processor.0.contains_key(&Container::from(1)));
        assert_eq!(processor.0[&Container::from(1)], 2);
        assert_eq!(processor.0[&Container::from(2)], 1);
    }

    #[test]
    fn top_x() {
        let containers = [1, 1, 1, 2];
        let containers_slice: &[usize] = &containers;
        let processor = Processor::from(containers_slice);

        let top_x = processor.top_x(1);

        assert_eq!(top_x.len(), 1);
        assert_eq!(top_x, vec![Container::from(1)]);
    }

    #[test]
    fn top_x_times() {
        let containers = [2, 3, 4];
        let containers_slice: &[usize] = &containers;
        let processor = Processor::from(containers_slice);

        let times = processor.top_x_times(3);

        assert_eq!(times, 24);
    }
}
