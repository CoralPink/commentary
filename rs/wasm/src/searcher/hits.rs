use crate::searcher::{algo::score, constants::*, doc::DocObject, matching::find_ascii_case_insensitive};

/// Character used to split header breadcrumbs
const SCORE_HEADER_PARSE: char = '»';

/// Calculates a relevance score for a search term within a document header.
/// The score is boosted inversely proportional to header length, with the boost
/// decaying at a rate controlled by SCORE_HEADER_LENGTH_DECAY_EXPONENT.
///
/// # Arguments
/// * `term` - The search term to match
/// * `header` - The final breadcrumb section
fn get_header_score(term: &str, header: &str) -> usize {
    let score = score::compute(term, header);
    if score == 0 {
        return 0;
    }

    let len = header.len().max(1) as f32;
    let boost = SCORE_HEADER_BOOST_BASE * (1.0 / len.powf(SCORE_HEADER_LENGTH_DECAY_EXPONENT));
    (score as f32 * boost).round() as usize
}

fn get_body_score(term: &str, body: &str) -> usize {
    score::compute(term, body)
}

/// Represents a single search result with its relevance score.
/// Contains a reference to the matched document and its parsed ID.
pub struct Hit<'a> {
    pub score: usize,
    pub id: usize,

    pub(super) doc: &'a DocObject,
}

fn compare_hits(a: &Hit<'_>, b: &Hit<'_>) -> std::cmp::Ordering {
    b.score.cmp(&a.score).then_with(|| a.id.cmp(&b.id))
}

#[derive(Default)]
pub struct HitList<'a>(Vec<Hit<'a>>);

impl<'a> IntoIterator for HitList<'a> {
    type Item = Hit<'a>;
    type IntoIter = <Vec<Hit<'a>> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

fn calc(terms: &[String], doc: &DocObject) -> Option<usize> {
    let header = doc
        .breadcrumbs
        .rsplit(SCORE_HEADER_PARSE)
        .next()
        .unwrap_or_default()
        .trim();

    // Reject missing initials before a long earlier term can trigger repeated prefix comparisons.
    if terms.len() > 1 {
        for term in terms {
            let initial = &term[..term.chars().next()?.len_utf8()];
            if find_ascii_case_insensitive(header, initial, 0).is_none()
                && find_ascii_case_insensitive(&doc.body, initial, 0).is_none()
            {
                return None;
            }
        }
    }

    let mut score = 0;

    for token in terms {
        let header_score = get_header_score(token, header);
        let body_score = get_body_score(token, &doc.body);

        if header_score == 0 && body_score == 0 {
            return None;
        }

        score += header_score + body_score;
    }

    Some(score)
}

pub fn compute<'a, I>(terms: &[String], docs: I) -> HitList<'a>
where
    I: IntoIterator<Item = &'a DocObject>,
{
    if terms.is_empty() {
        return HitList::default();
    }

    let mut results = Vec::with_capacity(LIMIT_RESULTS / terms.len());

    for doc in docs {
        let Some(score) = calc(terms, doc) else {
            continue;
        };
        if score < SCORE_LOWER_LIMIT {
            continue;
        }

        if let Ok(id) = doc.id.parse::<usize>() {
            results.push(Hit { doc, score, id });
        }
    }

    if results.len() > LIMIT_RESULTS {
        results.select_nth_unstable_by(LIMIT_RESULTS, compare_hits);
        results.truncate(LIMIT_RESULTS);
    }

    results.sort_unstable_by(compare_hits);

    HitList(results)
}

#[cfg(test)]
#[path = "../../tests/searcher/hits.rs"]
mod tests;
