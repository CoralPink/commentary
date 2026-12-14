/// Maximum number of search results
pub const LIMIT_RESULTS: usize = 100;
/// Maximum number of search words (entering more words than this will simply be ignored).
pub const SEARCH_TERM_MAX: usize = 8;

/// Minimum required search match score
pub const SCORE_LOWER_LIMIT: usize = 40;

/// Base multiplier for header match scores
pub const SCORE_HEADER_BOOST_BASE: f32 = 8.0;
/// Controls how quickly the header boost decays as header length increases
pub const SCORE_HEADER_LENGTH_DECAY_EXPONENT: f32 = 0.4;

/// Number of words considered for teaser/highlight calculation.
pub const TEASER_WORD_COUNT: usize = 256;

/// Estimated maximum number of tokens for a single document.
pub const EXCERPT_TOKENS_MAX: usize = 24;
