use crate::observer::{SortObserver, VisualArray};

/// Sorts a slice by repeatedly swapping out-of-order adjacent values.
///
/// Each right-to-left pass moves the smallest remaining value to the front.
/// The algorithm stops early when a pass performs no swaps. It is stable,
/// takes `O(n²)` time in the worst case (`O(n)` when already sorted), and uses
/// `O(1)` auxiliary space. Comparisons and swaps are reported to `observer`.
pub fn bubble_sort<T, O>(array: &mut [T], observer: &mut O)
where
    T: Ord,
    O: SortObserver<T>,
{
    let mut arr = VisualArray::new(array, observer);
    let len = arr.len();

    for i in 0..len {
        let mut swapped = false;

        for j in ((i + 1)..len).rev() {
            if arr.compare(j, j - 1).is_lt() {
                arr.swap(j, j - 1);
                swapped = true;
            }
        }

        if !swapped {
            break;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::observer::NoOpObserver;

    #[test]
    fn test_bubble_sort() {
        let mut array = vec![3, 5, 1, 6, 4, 6, 5];
        bubble_sort(&mut array, &mut NoOpObserver);
        assert_eq!(array, [1, 3, 4, 5, 5, 6, 6]);
    }
}
