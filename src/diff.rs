#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffTag {
    Equal,
    Delete,
    Insert,
}

impl DiffTag {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Equal => "equal",
            Self::Delete => "delete",
            Self::Insert => "insert",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub tag: DiffTag,
    pub left_line: Option<usize>,
    pub right_line: Option<usize>,
    pub left_text: String,
    pub right_text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiffSummary {
    pub added: usize,
    pub removed: usize,
    pub unchanged: usize,
}

/// Computes a pure-`std` LCS line-by-line diff between `left` and `right`.
pub fn compute_line_diff(left: &str, right: &str) -> (Vec<DiffLine>, DiffSummary) {
    let a: Vec<&str> = left.lines().collect();
    let b: Vec<&str> = right.lines().collect();
    let n = a.len();
    let m = b.len();

    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            if a[i] == b[j] {
                dp[i][j] = dp[i + 1][j + 1] + 1;
            } else {
                dp[i][j] = dp[i + 1][j].max(dp[i][j + 1]);
            }
        }
    }

    let mut out = Vec::new();
    let mut summary = DiffSummary::default();
    let (mut i, mut j) = (0usize, 0usize);

    while i < n && j < m {
        if a[i] == b[j] {
            out.push(DiffLine {
                tag: DiffTag::Equal,
                left_line: Some(i + 1),
                right_line: Some(j + 1),
                left_text: a[i].to_string(),
                right_text: b[j].to_string(),
            });
            summary.unchanged += 1;
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            out.push(DiffLine {
                tag: DiffTag::Delete,
                left_line: Some(i + 1),
                right_line: None,
                left_text: a[i].to_string(),
                right_text: String::new(),
            });
            summary.removed += 1;
            i += 1;
        } else {
            out.push(DiffLine {
                tag: DiffTag::Insert,
                left_line: None,
                right_line: Some(j + 1),
                left_text: String::new(),
                right_text: b[j].to_string(),
            });
            summary.added += 1;
            j += 1;
        }
    }

    while i < n {
        out.push(DiffLine {
            tag: DiffTag::Delete,
            left_line: Some(i + 1),
            right_line: None,
            left_text: a[i].to_string(),
            right_text: String::new(),
        });
        summary.removed += 1;
        i += 1;
    }

    while j < m {
        out.push(DiffLine {
            tag: DiffTag::Insert,
            left_line: None,
            right_line: Some(j + 1),
            left_text: String::new(),
            right_text: b[j].to_string(),
        });
        summary.added += 1;
        j += 1;
    }

    (out, summary)
}
