// Tesseract renders TSV followed by its ordinary text when both renderers
// target stdout. Use TSV only to decide which physical line breaks are soft;
// preserve the engine's original characters, spaces, and reading order.
const HEADER: &str =
    "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext";

struct Line {
    page: i32,
    block: i32,
    paragraph: i32,
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    words: usize,
    first_word_width: i32,
    word_right: i32,
    max_word_gap: i32,
    first_confidence: f32,
    compact: String,
}

impl Line {
    fn right(&self) -> i32 {
        self.left + self.width
    }

    fn aligned(&self, other: &Self) -> bool {
        let h = self.height.min(other.height);
        self.page == other.page
            && h > 0
            && self.height.max(other.height) * 10 <= h * 15
            && (self.left - other.left).abs() <= (h / 2).max(3)
    }
}

fn layout(output: &str) -> Option<(&str, Vec<Line>)> {
    let (header, rest) = output.split_once('\n')?;
    if header.trim_end_matches('\r') != HEADER {
        return None;
    }

    let mut lines = Vec::<Line>::new();
    let mut cursor = 0;
    for row in rest.split_inclusive('\n') {
        let cells: Vec<&str> = row
            .trim_end_matches(['\r', '\n'])
            .splitn(12, '\t')
            .collect();
        let rank = match cells.first().and_then(|cell| cell.parse::<u8>().ok()) {
            Some(rank @ 1..=5) if cells.len() == 12 => rank,
            _ => break,
        };
        let numeric = |index: usize| {
            let v = cells[index].parse::<i32>().ok()?;
            (0..=100_000).contains(&v).then_some(v)
        };
        if rank == 4 {
            lines.push(Line {
                page: numeric(1)?,
                block: numeric(2)?,
                paragraph: numeric(3)?,
                left: numeric(6)?,
                top: numeric(7)?,
                width: numeric(8)?,
                height: numeric(9)?,
                words: 0,
                first_word_width: 0,
                word_right: 0,
                max_word_gap: 0,
                first_confidence: 0.0,
                compact: String::new(),
            });
        } else if rank == 5 {
            let line = lines.last_mut()?;
            let word = cells[11].trim();
            if !word.is_empty() {
                if line.words == 0 {
                    line.first_word_width = numeric(8)?;
                    line.first_confidence = cells[10].parse().unwrap_or(100.0);
                } else {
                    line.max_word_gap = line.max_word_gap.max(numeric(6)? - line.word_right);
                }
                line.word_right = numeric(6)? + numeric(8)?;
                line.words += 1;
                line.compact
                    .extend(word.chars().filter(|ch| !ch.is_whitespace()));
            }
        }
        cursor += row.len();
    }
    lines.retain(|line| line.words > 0);
    Some((&rest[cursor..], lines))
}

fn structured(text: &str) -> bool {
    if text.starts_with(['-', '+', '•', '–', '—', '▪', '◦', '*', '#', '>'])
        || text.contains(['{', '}', '|', '\t'])
        || text.contains(" = ")
        || text.contains("  ")
    {
        return true;
    }
    let label = text.split_whitespace().next().unwrap_or_default();
    let numbered = label
        .trim_start_matches('(')
        .strip_suffix(['.', ')', ':'])
        .is_some_and(|number| {
            !number.is_empty() && number.chars().all(|c| c.is_ascii_digit() || c == '.')
        });
    let lettered = label.chars().count() == 2
        && label.ends_with(')')
        && label.starts_with(|c: char| c.is_ascii_alphabetic());
    numbered || lettered
}

fn soft_wrap(lines: &[Line], text: &[&str], index: usize) -> bool {
    let (before, after) = (&lines[index], &lines[index + 1]);
    let (left, right) = (text[index], text[index + 1]);
    let height = before.height.max(after.height);
    let gap = after.top - before.top - before.height;
    if !before.aligned(after)
        || gap < -(height / 5)
        || gap * 10 > height * 9
        || before.words < 6
        || before.width < height * 11
        || structured(left)
        || structured(right)
        || left.ends_with(['.', '?', '!', ':', '-', '‐', '–', '—', '…'])
        || !right.starts_with(char::is_lowercase)
    {
        return false;
    }

    // Compare nearby, similarly aligned rows. Short lines and larger gaps
    // usually mark a true paragraph break, even if its next word is lowercase.
    let start = index.saturating_sub(4);
    let end = (index + 6).min(lines.len());
    let margin = lines[start..end]
        .iter()
        .filter(|row| before.aligned(row) && (before.top - row.top).abs() <= height * 12)
        .map(Line::right)
        .max()
        .unwrap_or_else(|| before.right());
    if margin - before.right() > height * 2 {
        return false;
    }
    let tighter_gap = lines[start..end]
        .windows(2)
        .filter(|pair| {
            before.aligned(&pair[0]) && before.aligned(&pair[1]) && pair[0].top < pair[1].top
        })
        .map(|pair| pair[1].top - pair[0].top - pair[0].height)
        .filter(|local_gap| *local_gap >= -(height / 5))
        .min()
        .unwrap_or(gap);
    gap <= tighter_gap + height / 3
}

fn sparse_pair(before: &Line, after: &Line) -> bool {
    let h = before.height.max(after.height);
    let step = after.top - before.top;
    before.aligned(after)
        && before.block.checked_add(1) == Some(after.block)
        && step * 10 >= h * 9
        && step * 10 <= h * 17
}

// Sparse OCR can report each row of a narrow text bubble as a separate block.
// Only cross those boundaries in a run with an even line pitch and enough
// evidence that the next word would not fit on the preceding visual line.
fn sparse_wraps(lines: &[Line], text: &[&str]) -> Vec<bool> {
    let mut joins = vec![false; lines.len().saturating_sub(1)];
    let mut start = 0;
    while start + 2 < lines.len() {
        if !sparse_pair(&lines[start], &lines[start + 1])
            || (start > 0
                && lines[start - 1].page == lines[start].page
                && lines[start - 1].block == lines[start].block)
        {
            start += 1;
            continue;
        }
        let pitch = lines[start + 1].top - lines[start].top;
        let tolerance = (lines[start].height / 5).max(2);
        let mut end = start + 1;
        while end < lines.len()
            && sparse_pair(&lines[end - 1], &lines[end])
            && (lines[end].top - lines[end - 1].top - pitch).abs() <= tolerance
            && (lines[end].left - lines[start].left).abs() <= tolerance
            && !(end + 1 < lines.len()
                && lines[end].page == lines[end + 1].page
                && lines[end].block == lines[end + 1].block)
        {
            end += 1;
        }
        if end - start < 3 {
            start += 1;
            continue;
        }
        let right_edge = lines[start..end].iter().map(Line::right).max().unwrap();
        let mut prior_wraps = 0;
        for i in start..end - 1 {
            let (before, after) = (&lines[i], &lines[i + 1]);
            let (left, right) = (text[i], text[i + 1]);
            let closes_sentence = left.ends_with(['.', '?', '!', '…']);
            let wraps = before.words >= 4
                && after.words >= 2
                && before.width >= before.height * 7
                && !structured(left)
                && !structured(right)
                && !left.ends_with([':', ';', '-', '‐', '–', '—'])
                && right.starts_with(char::is_alphabetic)
                && before.right() + after.first_word_width > right_edge + before.height / 4
                && (!closes_sentence || prior_wraps >= 2);
            joins[i] = wraps;
            prior_wraps = if wraps { prior_wraps + 1 } else { 0 };
        }
        start = end;
    }
    joins
}

fn matched_spans<'a>(raw: &'a str, lines: &[Line]) -> Option<Vec<(usize, &'a str)>> {
    let mut spans = Vec::new();
    let mut offset = 0;
    for row in raw.split_inclusive('\n') {
        let trimmed = row.trim();
        if !trimmed.is_empty() {
            let start = offset + row.len() - row.trim_start().len();
            spans.push((start, trimmed));
        }
        offset += row.len();
    }
    if lines.len() != spans.len()
        || lines.iter().zip(&spans).any(|(line, (_, text))| {
            !line
                .compact
                .chars()
                .eq(text.chars().filter(|c| !c.is_whitespace()))
        })
    {
        return None;
    }
    Some(spans)
}

// For comparison only: ignore punctuation and allow a thin vertical stroke to
// be recognized as I by one pass and | by the other. Never rewrite OCR text.
fn word_signature(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || *c == '|')
        .map(|c| if c == '|' { 'I' } else { c })
        .collect()
}

pub fn fragmented_prose(output: &str) -> Option<Vec<String>> {
    let (raw, lines) = layout(output)?;
    if !(2..=12).contains(&lines.len()) {
        return None;
    }
    let spans = matched_spans(raw.trim(), &lines)?;
    let body: Vec<_> = lines.iter().filter(|l| l.words >= 2).collect();
    let first = *body.first()?;
    if body.len() < 2
        || body
            .iter()
            .any(|l| l.height < 28 || !first.aligned(l) || l.max_word_gap > l.height * 2)
    {
        return None;
    }
    // A detached quote can become its own low-confidence block, even BEFORE
    // the row it belongs to. Only ignore a small fragment overlapping that row.
    for (line, (_, text)) in lines.iter().zip(spans) {
        if line.words >= 2 {
            // An isolated bar in prose is ambiguous; repeated bars, code,
            // headings and list markers should not trigger a block retry.
            if text.matches('|').count() > 1 || structured(&text.replace(" | ", " I ")) {
                return None;
            }
        } else if line.first_confidence >= 55.0
            || line.compact.chars().count() > 4
            || !body.iter().any(|l| {
                line.page == l.page
                    && line.height * 2 <= l.height
                    && line.width <= 2 * l.height
                    && line.left >= l.left
                    && line.left <= l.right()
                    && line.right() <= l.right() + l.height
                    && line.top >= l.top - l.height / 4
                    && line.top + line.height <= l.top + l.height
            })
        {
            return None;
        }
    }
    let edge = body.iter().map(|l| l.right()).max()?;
    for pair in body.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let pitch = b.top - a.top;
        if a.words < 4
            || a.block == b.block
            || !a.aligned(b)
            || pitch < a.height * 3 / 4
            || pitch > a.height * 7 / 4
            || a.right() + b.first_word_width <= edge
        {
            return None;
        }
    }
    Some(body.iter().map(|l| word_signature(&l.compact)).collect())
}

pub fn recover_block(block: &str, expected: &[String]) -> Option<String> {
    let (raw, lines) = layout(block)?;
    matched_spans(raw.trim(), &lines)?;
    let first = lines.first()?;
    if lines.len() != expected.len()
        || lines.iter().zip(expected).any(|(l, anchor)| {
            (l.page, l.block, l.paragraph) != (first.page, first.block, first.paragraph)
                || word_signature(&l.compact) != *anchor
        })
    {
        return None;
    }
    // Use the ordinary reflow checks as a second opinion. A real hard break,
    // structure or unmatched text/TSV must not be turned into a paragraph.
    let result = reflow(block);
    (!result.is_empty() && !result.contains('\n')).then_some(result)
}

/// Only rewrite gaps whose OCR geometry and original recognized text agree.
pub fn reflow(output: &str) -> String {
    let Some((raw, lines)) = layout(output) else {
        return output.trim().to_owned();
    };
    let raw = raw.trim();
    let Some(spans) = matched_spans(raw, &lines) else {
        return raw.to_owned();
    };
    let texts: Vec<_> = spans.iter().map(|(_, text)| *text).collect();
    let sparse = sparse_wraps(&lines, &texts);
    let mut cursor = 0;
    let mut result = String::with_capacity(raw.len());
    for index in 0..spans.len().saturating_sub(1) {
        if sparse[index] || soft_wrap(&lines, &texts, index) {
            let end = spans[index].0 + spans[index].1.len();
            result.push_str(&raw[cursor..end]);
            result.push(' ');
            cursor = spans[index + 1].0;
        }
    }
    result.push_str(&raw[cursor..]);
    result
}
