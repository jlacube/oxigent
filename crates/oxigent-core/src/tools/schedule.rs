//! Scheduling classes of tool calls (C001-REQ-0318 to C001-REQ-0320, C001-IF-012 §1; C001-T-022).
//!
//! Consecutive read-only calls form one group that runs concurrently; every mutating call is a
//! group of its own. Groups run in call order, so results keep the order of the calls.

/// The groups of a response's calls: indices into the call list, in call order.
///
/// # Examples
///
/// ```
/// use oxigent_core::tools::schedule::groups;
///
/// // read, read, write, read
/// assert_eq!(groups(&[true, true, false, true]), vec![vec![0, 1], vec![2], vec![3]]);
/// ```
#[must_use]
pub fn groups(read_only: &[bool]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (index, &concurrent) in read_only.iter().enumerate() {
        match out.last_mut() {
            Some(group) if concurrent && group.first().is_some_and(|&first| read_only[first]) => {
                group.push(index);
            }
            _ => out.push(vec![index]),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_groups_consecutive_read_only_calls() {
        assert!(groups(&[]).is_empty());
        assert_eq!(groups(&[false, false]), vec![vec![0], vec![1]]);
        assert_eq!(groups(&[true, true, true]), vec![vec![0, 1, 2]]);
        assert_eq!(
            groups(&[false, true, true, false, true]),
            vec![vec![0], vec![1, 2], vec![3], vec![4]]
        );
    }
}
