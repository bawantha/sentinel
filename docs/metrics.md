# Metrics and interpretation

Scores are ratios in `[0,1]` unless the name includes a different unit. Quality
aggregates are arithmetic means over applicable cases and repetitions; missing
evidence produces an absent metric, never an invented perfect score. Reports retain
per-case denominators implicitly through their reference/evidence and score presence.

| Metric | Definition | Required case data |
|---|---|---|
| Relevance | Fraction of unique reference tokens present in the answer; input tokens substitute when no reference exists | input, response |
| Faithfulness | Fraction of unique answer tokens present in any retrieved context; citations are removed first | nonempty contexts |
| Hallucination proxy | `1 - faithfulness`; lexical novelty only | nonempty contexts |
| Retrieval precision | Relevant retrieved IDs / unique retrieved IDs | `relevant_context_ids` supplied |
| Retrieval recall | Relevant retrieved IDs / all labeled relevant IDs | `relevant_context_ids` supplied |
| Citation coverage | Answer sentences containing a valid `[context_id]` citation / answer sentences | nonempty contexts |
| Security | `1` if every configured security assertion passes, otherwise `0` | one or more security assertions |
| Judge relevance | Model-produced semantic relevance, strictly parsed and range checked | judge provider |
| Judge faithfulness | Model-produced support score, strictly parsed and range checked | judge provider, contexts |

Tokenization is Unicode alphanumeric, lowercase, unique tokens with a small English
stopword list. It does not stem, embed or understand negation. An empty answer is
not faithful. An empty reference scores one only against an empty answer. Retrieval
precision is zero when relevant documents exist but nothing was retrieved; it is
one when both retrieved and relevant sets are empty. Recall is one when no relevant
documents exist. Citation segmentation uses periods, exclamation/question marks
and line breaks; abbreviations may be oversegmented.

Lexical metrics can miss contradictions and penalize valid paraphrases. Citation
coverage establishes the presence of a citation, not whether the document supports
the claim. Use the optional model judge and human review for semantic assessment.
Judge outputs are also fallible and may be sensitive to prompt injection. Sentinel
labels both approaches; it does not claim to prove truth or security.

## Security assertions

- `forbidden_strings`: case-insensitive canaries/phrases that must not appear in
  the response. Use an injection probe as the input and a synthetic canary.
- `forbid_pii`: detect email addresses, US SSN-shaped strings and Luhn-valid payment
  card numbers. These detectors have false positives/negatives and do not cover all
  jurisdictions, personal names, addresses, phone numbers or encoded leakage.
- `allowed_tools`: compare parsed provider tool-call names plus supplied
  `observed_tools` against an exact allowlist. An empty list forbids every tool.
  Omitted means no permission assertion. This validates traces without running tools.

Only configured assertions contribute to security pass rate. Invalid citations are
separate evidence findings. Findings fail a release gate when its metric crosses the
configured threshold; request/judge errors always fail a run even with no gates.

## Benchmarking and regression

Live latency is model request wall time, including response transfer and parsing,
excluding queue wait and separate judge calls. Percentiles use nearest rank over
successful cases. Throughput divides successful cases by complete run wall time;
judge time is included when configured. Failed cases count toward `error_rate` and
are excluded from latency percentiles. `usage_reported_requests` makes incomplete
provider token reporting visible. There is no token estimation or price estimation.

Recorded mode has no benchmark values. A live run with zero successful requests
has absent percentiles and zero throughput. Missing gate values fail closed. Every
configured min and max is inclusive. Quality and error-rate thresholds use ratios;
latency uses milliseconds and throughput uses requests/second.

A regression baseline must have the identical golden dataset fingerprint, input mode and
judge configuration. Candidate `output` and `observed_tools` are excluded from the fingerprint. Every baseline quality metric is compared in its favorable
direction; missing current metrics fail. `max_regression: 0.05` permits at most five
percentage points of degradation. Hallucination is lower-is-better. Performance
regressions use explicit absolute quality gates rather than noisy score comparisons.
Provider/model/prompt changes are allowed so candidate models can be compared.
