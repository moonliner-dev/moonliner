//! Not doing the same maths twice.

/// Keeps the last result of some maths. Most knobs stand still most of the time, so there is
/// seldom anything new to work out.
#[derive(Clone)]
pub(crate) struct Memo<K, V>(Option<(K, V)>);

impl<K: Copy + PartialEq, V: Copy> Memo<K, V> {
    pub(crate) fn new() -> Self {
        Self(None)
    }

    pub(crate) fn get(&mut self, from: K, work_out: impl FnOnce(K) -> V) -> V {
        match self.0 {
            Some((last, result)) if last == from => result,
            _ => {
                let result = work_out(from);
                self.0 = Some((from, result));
                result
            }
        }
    }
}
