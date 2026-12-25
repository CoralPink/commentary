use crate::searcher::{algo::score, constants::*, doc::DocObject};

/// Character used to split header breadcrumbs
const SCORE_HEADER_PARSE: char = '»';

/// Calculates a relevance score for a search term within a document header.
/// The score is boosted inversely proportional to header length, with the boost
/// decaying at a rate controlled by SCORE_HEADER_LENGTH_DECAY_EXPONENT.
///
/// # Arguments
/// * `term` - The search term to match
/// * `breadcrumbs` - The document header path with sections separated by '»'
///
/// # Returns
/// A weighted score with higher values for shorter headers
fn get_header_score(term: &str, breadcrumbs: &str) -> usize {
    breadcrumbs
        .split(SCORE_HEADER_PARSE)
        .map(str::trim)
        .next_back()
        .map(|header| {
            let score = score::compute(term, header);

            if score == 0 {
                return 0;
            }

            let len = header.len().max(1) as f32;
            let boost = SCORE_HEADER_BOOST_BASE * (1.0 / len.powf(SCORE_HEADER_LENGTH_DECAY_EXPONENT));

            (score as f32 * boost).round() as usize
        })
        .unwrap_or(0)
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
    let mut score = 0;

    for token in terms {
        let header_score = get_header_score(token, &doc.breadcrumbs);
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
