use super::*;

#[test]
fn filters_unmatched_and_non_numeric_document_ids() {
    let docs = [
        DocObject::dummy("1", "rust search", "Guide"),
        DocObject::dummy("bad-id", "rust search", "Guide"),
        DocObject::dummy("2", "python only", "Guide"),
    ];
    let terms = vec!["rust".to_string()];

    let hits: Vec<_> = HitScorer::new(&terms).compute(docs.iter()).into_iter().collect();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, 1);
}

#[test]
fn requires_every_term_but_ignores_term_order() {
    let docs = [
        DocObject::dummy("1", "郎の後に太がある", "Guide"),
        DocObject::dummy("2", "太陽が昇る", "Guide"),
        DocObject::dummy("3", "太郎がいる", "Guide"),
    ];
    let terms = vec!["太".to_string(), "郎".to_string()];

    let mut ids: Vec<_> = HitScorer::new(&terms)
        .compute(docs.iter())
        .into_iter()
        .map(|hit| hit.id)
        .collect();
    ids.sort_unstable();

    assert_eq!(ids, vec![1, 3]);
}

#[test]
fn a_single_term_requires_a_contiguous_match() {
    let docs = [
        DocObject::dummy("1", "太陽が昇る", "Guide"),
        DocObject::dummy("2", "太郎がいる", "Guide"),
    ];
    let terms = vec!["太郎".to_string()];

    let ids: Vec<_> = HitScorer::new(&terms)
        .compute(docs.iter())
        .into_iter()
        .map(|hit| hit.id)
        .collect();

    assert_eq!(ids, vec![2]);
}

#[test]
fn sorts_equal_scores_by_numeric_id() {
    let docs = [
        DocObject::dummy("10", "rust search", "Guide"),
        DocObject::dummy("2", "rust search", "Guide"),
    ];
    let terms = vec!["rust".to_string()];

    let ids: Vec<_> = HitScorer::new(&terms)
        .compute(docs.iter())
        .into_iter()
        .map(|hit| hit.id)
        .collect();

    assert_eq!(ids, vec![2, 10]);
}

#[test]
fn ranks_a_short_matching_header_above_a_body_only_match() {
    let docs = [
        DocObject::dummy("0", "rust is a language", "Reference » General"),
        DocObject::dummy("1", "rust is a language", "rust"),
    ];
    let terms = vec!["rust".to_string()];

    let ids: Vec<_> = HitScorer::new(&terms)
        .compute(docs.iter())
        .into_iter()
        .map(|hit| hit.id)
        .collect();

    assert_eq!(ids.first(), Some(&1));
}

#[test]
fn enforces_the_result_limit() {
    let docs: Vec<_> = (0..(LIMIT_RESULTS + 5))
        .map(|id| DocObject::dummy(&id.to_string(), "rust search", "Guide"))
        .collect();
    let terms = vec!["rust".to_string()];

    let hits: Vec<_> = HitScorer::new(&terms).compute(docs.iter()).into_iter().collect();
    assert_eq!(hits.len(), LIMIT_RESULTS);
    assert_eq!(hits.first().map(|hit| hit.id), Some(0));
    assert_eq!(hits.last().map(|hit| hit.id), Some(99));
}

#[test]
fn returns_no_hits_for_empty_terms_or_documents() {
    let docs = [DocObject::dummy("0", "rust search", "Guide")];
    assert_eq!(HitScorer::new(&[]).compute(docs.iter()).into_iter().count(), 0);

    let terms = vec!["rust".to_string()];
    assert_eq!(
        HitScorer::new(&terms)
            .compute(std::iter::empty::<&DocObject>())
            .into_iter()
            .count(),
        0
    );
}
