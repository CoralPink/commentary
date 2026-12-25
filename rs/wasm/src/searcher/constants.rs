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

/// Estimate the initial token capacity from the UTF-8 length of the document.
pub const EXCERPT_BYTES_PER_TOKEN: usize = 3;
pub const EXCERPT_MIN_INITIAL_CAPACITY: usize = 24;
pub const EXCERPT_MAX_INITIAL_CAPACITY: usize = 400;
