//! Exact diagnoses for a tiny, closed directed tester model.
type Report = (usize, usize, bool);

fn candidates(n: usize, budget: usize, reports: &[Report]) -> Result<Vec<u16>, &'static str> {
    if !(1..=12).contains(&n) || budget > n {
        return Err("expected 1 <= n <= 12 and 0 <= budget <= n");
    }
    let mut seen = [[false; 12]; 12];
    for &(observer, subject, _) in reports {
        if observer >= n || subject >= n || observer == subject || seen[observer][subject] {
            return Err("invalid or duplicate directed report");
        }
        seen[observer][subject] = true;
    }
    Ok((0_u16..(1 << n))
        .filter(|&mask| {
            mask.count_ones() as usize <= budget
                && reports.iter().all(|&(observer, subject, failed)| {
                    mask & (1 << observer) != 0 || (mask & (1 << subject) != 0) == failed
                })
        })
        .collect())
}

fn main() {
    let reports = [(0, 1, true), (1, 2, false), (2, 0, false)];
    for count in [2, 3] {
        let masks: Vec<_> = candidates(3, 1, &reports[..count])
            .unwrap()
            .iter()
            .map(|mask| format!("{mask:03b}"))
            .collect();
        println!("reports={count}: {}", masks.join(","));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn emit(rows: &[Vec<usize>], idx: usize, key: usize, scale: usize, mask: u16, table: &mut [Vec<u16>]) {
        if idx == rows.len() {
            table[key].push(mask);
        } else {
            for &state in &rows[idx] {
                emit(rows, idx + 1, key + scale * state, 3 * scale, mask, table);
            }
        }
    }

    #[test]
    fn exhaustive_three_node_syndromes() {
        let arcs: Vec<_> = (0..3)
            .flat_map(|a| (0..3).filter(move |&b| a != b).map(move |b| (a, b)))
            .collect();
        let mut possible = vec![Vec::new(); 729];
        // Construct legal observations under each true faulty set.
        for mask in 0_u16..8 {
            let faulty: Vec<_> = (0..3).filter(|&v| (mask / (2_u16.pow(v))) % 2 == 1).map(|v| v as usize).collect();
            let rows: Vec<_> = arcs.iter().map(|&(a, b)| {
                if faulty.contains(&a) { vec![0, 1, 2] }
                else if faulty.contains(&b) { vec![0, 2] }
                else { vec![0, 1] }
            }).collect();
            emit(&rows, 0, 0, 1, mask, &mut possible);
        }
        for (key, masks) in possible.iter().enumerate() {
            let mut tail = key;
            let mut reports = Vec::new();
            for &(a, b) in &arcs {
                match tail % 3 {
                    1 => reports.push((a, b, false)),
                    2 => reports.push((a, b, true)),
                    _ => {}
                }
                tail /= 3;
            }
            for budget in 0..=3 {
                let expected: Vec<_> = masks.iter().copied()
                    .filter(|m| m.count_ones() as usize <= budget).collect();
                assert_eq!(candidates(3, budget, &reports).unwrap(), expected);
            }
        }
    }

    #[test]
    fn boundary_and_validation() {
        assert_eq!(candidates(1, 1, &[]).unwrap(), [0, 1]);
        assert!(candidates(3, 0, &[(0, 1, true)]).unwrap().is_empty());
        assert_eq!(candidates(12, 0, &[]).unwrap(), [0]);
        assert!(candidates(0, 0, &[]).is_err());
        assert!(candidates(13, 1, &[]).is_err());
        assert!(candidates(2, 3, &[]).is_err());
        assert!(candidates(2, 1, &[(0, 0, false)]).is_err());
        assert!(candidates(2, 1, &[(0, 2, false)]).is_err());
        assert!(candidates(2, 1, &[(0, 1, false), (0, 1, true)]).is_err());
    }
}
