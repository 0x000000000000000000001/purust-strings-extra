use std::collections::HashMap;

pub fn levenshtein(a: &str, b: &str) -> i64 {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();

    if a_chars.is_empty() {
        return b_chars.len() as i64;
    }
    if b_chars.is_empty() {
        return a_chars.len() as i64;
    }

    let mut prev_row: Vec<usize> = (0..=b_chars.len()).collect();
    let mut next_col = 0usize;

    for (i, &ac) in a_chars.iter().enumerate() {
        next_col = i + 1;
        for (j, &bc) in b_chars.iter().enumerate() {
            let cur_col = next_col;
            let cost = usize::from(ac != bc);
            next_col = (prev_row[j] + cost).min(cur_col + 1).min(prev_row[j + 1] + 1);
            prev_row[j] = cur_col;
        }
        prev_row[b_chars.len()] = next_col;
    }

    next_col as i64
}

pub fn sorensenDiceCoefficient(a: &str, b: &str) -> f64 {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();

    if a_chars.len() < 2 || b_chars.len() < 2 {
        return 0.0;
    }
    if a_chars == b_chars {
        return 1.0;
    }

    let mut bigrams: HashMap<(char, char), usize> = HashMap::with_capacity(a_chars.len() - 1);
    for pair in a_chars.windows(2) {
        *bigrams.entry((pair[0], pair[1])).or_insert(0) += 1;
    }

    let mut intersection = 0usize;
    for pair in b_chars.windows(2) {
        if let Some(count) = bigrams.get_mut(&(pair[0], pair[1])) {
            if *count > 0 {
                *count -= 1;
                intersection += 1;
            }
        }
    }

    (2.0 * intersection as f64) / ((a_chars.len() + b_chars.len() - 2) as f64)
}
