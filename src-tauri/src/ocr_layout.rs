// Tesseract renders TSV followed by its ordinary text when both renderers
// target stdout. Use TSV only to decide which physical line breaks are soft;
// preserve the engine's original characters, spaces, and reading order.
const HEADER: &str =
    "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext";

struct Line {
    page: i32,
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    words: usize,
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
                left: numeric(6)?,
                top: numeric(7)?,
                width: numeric(8)?,
                height: numeric(9)?,
                words: 0,
                compact: String::new(),
            });
        } else if rank == 5 {
            let line = lines.last_mut()?;
            let word = cells[11].trim();
            if !word.is_empty() {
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

/// Only rewrite gaps whose OCR geometry and original recognized text agree.
pub fn reflow(output: &str) -> String {
    let Some((raw, lines)) = layout(output) else {
        return output.trim().to_owned();
    };
    let raw = raw.trim();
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
        return raw.to_owned();
    }
    let texts: Vec<_> = spans.iter().map(|(_, text)| *text).collect();
    let mut cursor = 0;
    let mut result = String::with_capacity(raw.len());
    for index in 0..spans.len().saturating_sub(1) {
        if soft_wrap(&lines, &texts, index) {
            let end = spans[index].0 + spans[index].1.len();
            result.push_str(&raw[cursor..end]);
            result.push(' ');
            cursor = spans[index + 1].0;
        }
    }
    result.push_str(&raw[cursor..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "Ekranın kenarına gelince uzun bir cümlenin ilk bölümü";
    const SECOND: &str = "bir sonraki satıra taşar ama aynı paragraf hâlâ orada";
    const THIRD: &str = "devam eder.";

    fn render(rows: &[(&str, i32, i32, i32)], raw: &str) -> String {
        let mut rendered = format!("{HEADER}\r\n1\t1\t0\t0\t0\t0\t0\t0\t720\t540\t-1\t\r\n");
        for (i, (text, x, y, w)) in rows.iter().enumerate() {
            rendered.push_str(&format!(
                "4\t1\t{}\t1\t1\t0\t{x}\t{y}\t{w}\t26\t-1\t\r\n",
                i + 1
            ));
            for (j, word) in text.split_whitespace().enumerate() {
                rendered.push_str(&format!(
                    "5\t1\t{}\t1\t1\t{}\t{x}\t{y}\t18\t26\t90.0\t{word}\r\n",
                    i + 1,
                    j + 1
                ));
            }
        }
        rendered.push_str(raw);
        rendered
    }

    #[test]
    fn joins_soft_wrap_even_if_sparse_ocr_found_three_separate_blocks() {
        let rows = [
            (FIRST, 12, 10, 510),
            (SECOND, 10, 52, 520),
            (THIRD, 11, 94, 140),
        ];
        let raw = format!("{FIRST}\r\n\r\n{SECOND}\r\n\r\n{THIRD}\r\n");
        assert_eq!(
            reflow(&render(&rows, &raw)),
            format!("{FIRST} {SECOND} {THIRD}")
        );
    }

    #[test]
    fn preserves_paragraph_gap_indent_columns_and_list_items() {
        let probes = [
            (SECOND, 10, 85, 520),
            (SECOND, 35, 52, 520),
            (SECOND, 600, 52, 520),
            ("2. öğe başka bir liste satırıdır", 10, 52, 430),
            ("• başka bir öğe burada başlar", 10, 52, 440),
            ("let n = call();", 10, 52, 270),
        ];
        for (text, x, y, w) in probes {
            let rows = [(FIRST, 10, 10, 520), (text, x, y, w)];
            let raw = format!("{FIRST}\n\n{text}");
            assert_eq!(reflow(&render(&rows, &raw)), raw);
        }
    }

    #[test]
    fn preserves_short_line_and_cjk_spacing() {
        let rows = [
            (FIRST, 10, 10, 260),
            (SECOND, 10, 52, 520),
            ("日本語の表示です。", 10, 94, 240),
        ];
        let raw = format!("{FIRST}\n\n{SECOND}\n\n日本語の表示です。");
        assert_eq!(reflow(&render(&rows, &raw)), raw);
    }

    #[test]
    fn falls_back_to_original_when_layout_does_not_match() {
        let rows = [(FIRST, 10, 10, 510), (SECOND, 10, 52, 520)];
        let raw = format!("{FIRST}\n\nbaşka metin burada.");
        assert_eq!(reflow(&render(&rows, &raw)), raw);
        assert_eq!(reflow("plaintext only"), "plaintext only");
    }
}
