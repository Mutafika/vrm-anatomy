//! 親子関係の走査

/// 親が必ず子より先に来る処理順。
///
/// glTF は joints の並びで親が先に来ることを保証しないため、親の結果を使う計算はこの順で回す。
/// 既に親が先なら元の順のまま。循環や範囲外の親は、そこで辿るのをやめる。
pub(crate) fn parents_first(parents: &[Option<usize>]) -> Vec<usize> {
    let mut visited = vec![false; parents.len()];
    let mut order = Vec::with_capacity(parents.len());
    let mut chain = Vec::new();
    for start in 0..parents.len() {
        let mut current = Some(start);
        while let Some(i) = current.filter(|&i| i < parents.len() && !visited[i]) {
            visited[i] = true;
            chain.push(i);
            current = parents[i];
        }
        order.extend(chain.drain(..).rev());
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parents_first() {
        assert_eq!(parents_first(&[None, Some(0), Some(0), Some(2)]), [0, 1, 2, 3]);
        assert_eq!(parents_first(&[Some(2), Some(0), None]), [2, 0, 1]);
        // 壊れた入力でも止まり、全要素を 1 回ずつ返す
        assert_eq!(parents_first(&[Some(1), Some(0), Some(9)]).len(), 3);
    }
}
