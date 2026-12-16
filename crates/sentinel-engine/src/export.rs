//! Portable report rendering; HTML is escaped and CSV cells are formula-safe.
use sentinel_domain::{Error, Result, RunReport};
pub fn render(report: &RunReport, format: &str) -> Result<String> {
    match format {
        "json" => serde_json::to_string_pretty(report).map_err(|e| Error::Config(e.to_string())),
        "csv" => {
            let mut output=String::from("case_id,iteration,latency_ms,input_tokens,output_tokens,relevance,faithfulness,security,error,findings,output\r\n");
            for case in &report.cases {
                let mut row = vec![
                    case.case_id.clone(),
                    case.iteration.to_string(),
                    case.latency_ms.map(|v| v.to_string()).unwrap_or_default(),
                    case.usage.input.to_string(),
                    case.usage.output.to_string(),
                ];
                for metric in [
                    sentinel_domain::Metric::Relevance,
                    sentinel_domain::Metric::Faithfulness,
                    sentinel_domain::Metric::Security,
                ] {
                    row.push(
                        case.scores
                            .get(&metric)
                            .map(|v| v.to_string())
                            .unwrap_or_default(),
                    );
                }
                row.push(case.error.clone().unwrap_or_default());
                row.push(
                    case.findings
                        .iter()
                        .map(|f| format!("{}: {}", f.category, f.message))
                        .collect::<Vec<_>>()
                        .join("; "),
                );
                row.push(case.output.clone());
                output.push_str(&row.iter().map(|s| csv(s)).collect::<Vec<_>>().join(","));
                output.push_str("\r\n");
            }
            Ok(output)
        }
        "markdown" => {
            let mut output=format!("# {}\n\nRun: `{}` · Status: {:?} · Mode: {:?}\n\nLexical scores are heuristic diagnostics.\n\n| Metric | Value |\n|---|---:|\n",md(&report.name.replace(['\n','\r','#']," ")),report.id,report.status,report.config.mode);
            for (metric, score) in &report.scores {
                output.push_str(&format!("| {metric:?} | {score:.4} |\n"));
            }
            output.push_str("\n## Quality gates\n\n| Metric | Value | Minimum | Maximum | Result |\n|---|---:|---:|---:|---|\n");
            for gate in &report.gates {
                output.push_str(&format!(
                    "| {:?} | {} | {} | {} | {} |\n",
                    gate.metric,
                    optional(gate.value),
                    optional(gate.min),
                    optional(gate.max),
                    if gate.passed { "Passed" } else { "Failed" }
                ));
            }
            output.push_str(
                "\n## Case evidence\n\n| Case | Error | Findings | Output |\n|---|---|---|---|\n",
            );
            for case in &report.cases {
                output.push_str(&format!(
                    "| {} | {} | {} | {} |\n",
                    md(&case.case_id),
                    md(case.error.as_deref().unwrap_or("")),
                    md(&case
                        .findings
                        .iter()
                        .map(|f| format!("{}: {}", f.category, f.message))
                        .collect::<Vec<_>>()
                        .join("; ")),
                    md(&case.output)
                ));
            }
            Ok(output)
        }
        "html" => Ok(render_html(report)),
        _ => Err(Error::Config(
            "format must be json, csv, markdown or html".into(),
        )),
    }
}
fn optional(value: Option<f64>) -> String {
    value
        .map(|v| format!("{v:.4}"))
        .unwrap_or_else(|| "—".into())
}
fn render_html(report: &RunReport) -> String {
    let scores = report
        .scores
        .iter()
        .map(|(metric, value)| format!("<tr><td>{metric:?}</td><td>{value:.4}</td></tr>"))
        .collect::<String>();
    let gates = report
        .gates
        .iter()
        .map(|g| {
            format!(
                "<tr><td>{:?}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                g.metric,
                optional(g.value),
                optional(g.min),
                optional(g.max),
                if g.passed { "Passed" } else { "Failed" }
            )
        })
        .collect::<String>();
    let cases=report.cases.iter().map(|case| {
        let findings=case.findings.iter().map(|f|format!("<li><strong>{}</strong>: {}</li>",html(&f.category),html(&f.message))).collect::<String>();
        let contexts=case.contexts.iter().map(|c|format!("<p><code>[{}]</code> {}</p>",html(&c.id),html(&c.text))).collect::<String>();
        format!("<article><h3>{} · repetition {}</h3><p>{}</p><h4>Input</h4><pre>{}</pre><h4>Reference</h4><pre>{}</pre><h4>Response</h4><pre>{}</pre><ul>{findings}</ul><details><summary>Retrieved contexts and observed tools</summary>{contexts}<p>Tools: {}</p></details></article>",html(&case.case_id),case.iteration+1,html(case.error.as_deref().unwrap_or(if case.findings.is_empty(){"Completed"}else{"Review findings"})),html(&case.input),html(case.expected_output.as_deref().unwrap_or("No reference")),html(&case.output),html(&case.observed_tools.join(", ")))
    }).collect::<String>();
    format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<title>Sentinel evaluation report</title><style>
body{{font:15px system-ui;max-width:1100px;margin:40px auto;padding:20px;color:#202b2a;line-height:1.6}}
table{{border-collapse:collapse;width:100%;margin-bottom:30px}}td,th{{padding:10px;border:1px solid #ccc;text-align:left}}
pre{{white-space:pre-wrap;overflow-wrap:anywhere;background:#f1f5f4;padding:14px;border-radius:6px}}
article{{border-top:1px solid #ccd8d4;padding:20px 0}}h2{{margin-top:40px}}h4{{margin-bottom:5px}}
</style></head><body><h1>{}</h1><p>Run: {} · Status: {:?} · Mode: {:?} · {} cases</p>
<p>Lexical scores are heuristic diagnostics and do not prove factual truth or security. Latency is in milliseconds and throughput in requests/second.</p>
<h2>Metrics</h2><table><thead><tr><th>Metric</th><th>Value</th></tr></thead><tbody>{scores}</tbody></table>
<h2>Quality gates</h2><table><thead><tr><th>Metric</th><th>Observed</th><th>Minimum</th><th>Maximum</th><th>Result</th></tr></thead><tbody>{gates}</tbody></table>
<h2>Case evidence</h2>{cases}</body></html>"#,
        html(&report.name),
        html(&report.id),
        report.status,
        report.config.mode,
        report.cases.len()
    )
}
fn html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn md(s: &str) -> String {
    html(s)
        .replace('|', "&#124;")
        .replace('\n', "<br>")
        .replace('\r', "")
}
fn csv(s: &str) -> String {
    let prefix = if s.trim_start().starts_with(['=', '+', '-', '@', '\t', '\r']) {
        "'"
    } else {
        ""
    };
    format!("\"{prefix}{}\"", s.replace('"', "\"\""))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escapes_html() {
        assert_eq!(html("<script>&"), "&lt;script&gt;&amp;");
    }
    #[test]
    fn protects_spreadsheet_formulas() {
        assert_eq!(csv("=1+1"), "\"'=1+1\"");
    }
}
