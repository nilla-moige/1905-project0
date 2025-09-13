/// Returns the sqrt of `n`
///
/// Using built-in square root functions is not allowed.
pub fn sqrt(n: u32) -> u32 {
    if n < 2 {
        return n;
    }
    let mut l = 1;
    let mut r = n / 2;  
    while l <= r {
        let mid = l + (r - l) / 2;
        let mid_squared = mid * mid;
        if mid_squared == n {
            return mid;
        } else if mid_squared < n {
            l = mid + 1;
        } else {
            r = mid - 1;
        }
    }
    r
}

/// Consumes a sorted list of integers and a query integer. Returns the index of the query integer
///
/// Note that a 3-valued comparison between numbers `a` and `b` can be done easily:
/// ```rust,ignore
/// match a.cmp(&b) {
///    std::cmp::Ordering::Less => { ... },
///    std::cmp::Ordering::Greater => { ... },
///    std::cmp::Ordering::Equal => { ... },
/// }
/// ```
pub fn binary_search(arr: &[i32], query: i32) -> Option<u32> {
    let (mut left, mut right) = (0, arr.len() as i32 - 1);
    while left <= right {
        let mid = left + (right - left) / 2;
        match arr[mid as usize].cmp(&query) {
            std::cmp::Ordering::Less => left = mid + 1,
            std::cmp::Ordering::Greater => right = mid - 1,
            std::cmp::Ordering::Equal => return Some(mid as u32),
        }
    }
    None
}

/// Consumes a list of numbers representing daily rainfall. The list may contain -999 signifying
/// the end of data of interest. Returns the average of non-negative values up to the first
/// occurrence of -999 (if it occurs). There may be negative numbers other -999 in the list.
/// Returns None if the average is incomputable.
///
/// example: rainfall([6, 8, -1, 1, -999, 4, 5, 6]) -> Some(5.0)
pub fn rainfall(values: &[i32]) -> Option<f64> {
    let mut total = 0;
    let mut count = 0;
    for &value in values {
        if value == -999 {
            break;
        }
        if value >= 0 {
            total += value;
            count += 1;
        }
    }
    if count == 0 {
        None
    } else {
        Some(total as f64 / count as f64)
    }
}
