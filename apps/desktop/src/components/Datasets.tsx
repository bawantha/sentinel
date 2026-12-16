import type { Dataset } from "../types";
import { ChevronRight, Database, FileJson2, Play, Upload } from "lucide-react";

export function Datasets({
  datasets,
  onImport,
  onDemo,
  disabled,
}: {
  datasets: Dataset[];
  onImport: () => void;
  onDemo: () => void;
  disabled: boolean;
}) {
  return (
    <>
      <div className="inline-note">
        <Database size={21} />
        <div>
          <strong>Golden data, consistent comparisons</strong>
          <p>
            Each case holds an input, optional expected answer, retrieved
            contexts and security policies. Dataset fingerprints protect
            regression comparisons from mismatched inputs.
          </p>
        </div>
      </div>
      <section className="panel">
        <div className="panel-title">
          <h2>
            Dataset library{" "}
            <span className="count-badge">{datasets.length}</span>
          </h2>
          <button className="text-button" disabled={disabled} onClick={onDemo}>
            <Play size={14} />
            Load & run example
          </button>
        </div>
        {datasets.length ? (
          <div className="dataset-list">
            {datasets.map((dataset) => (
              <details className="dataset-item" key={dataset.id}>
                <summary>
                  <span className="dataset-icon">
                    <FileJson2 size={22} />
                  </span>
                  <div>
                    <strong>{dataset.name}</strong>
                    <span>{dataset.id}</span>
                  </div>
                  <span className="tag">{dataset.cases.length} cases</span>
                  <ChevronRight size={17} />
                </summary>
                <div className="dataset-cases">
                  {dataset.cases.map((c) => (
                    <div key={c.id}>
                      <code>{c.id}</code>
                      <p>{c.input}</p>
                      <span className="muted small">
                        {c.contexts?.length ?? 0} contexts ·{" "}
                        {c.expected_output
                          ? "Reference answer"
                          : "No reference"}
                        {c.security ? " · Security policy" : ""}
                      </span>
                    </div>
                  ))}
                </div>
              </details>
            ))}
          </div>
        ) : (
          <div className="empty-state">
            <Database size={26} />
            <h2>A home for your test cases</h2>
            <p>
              Import a JSON dataset or explore the bundled support assistant
              suite.
            </p>
            <button className="button" onClick={onImport}>
              <Upload size={15} />
              Import dataset
            </button>
          </div>
        )}
      </section>
      <p className="muted small">
        Importing an existing dataset ID updates that dataset. Saved reports
        retain their original dataset fingerprint and results.
      </p>
    </>
  );
}
