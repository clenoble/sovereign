//! Phone numbers as they are written (spec ch. 09, C-PHONE): read where the patterns live, in
//! `sovereign-skills`, so that the regex stage and the redactor share one detection. Named here too
//! for the callers that reach it through the PII pipeline.

pub use sovereign_skills::skills::phone::{phone_candidates, phone_tables_built_on, warm_phone_tables, written_phone_numbers};
