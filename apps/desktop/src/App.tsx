import { Datasets } from "./components/Datasets";
import { Providers } from "./components/Providers";
import { NewRun } from "./components/NewRun";
import { RunDetail } from "./components/RunDetail";
import {
  Status,
  ScoreBars,
  GateList,
  PerformanceView,
} from "./components/EvaluationWidgets";
import {
  Activity,
  ArrowDownToLine,
  ArrowRight,
  CheckCheck,
  ChevronRight,
  CircleHelp,
  Database,
  FlaskConical,
  Gauge,
  LoaderCircle,
  Menu,
  Moon,
  Play,
  Plus,
  Search,
  Shield,
  ShieldCheck,
  SlidersHorizontal,
  Sun,
  Upload,
  X,
  Cable,
  BookOpen,
  ExternalLink,
} from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "./api";
import { dateLabel, errorMessage, valueLabel } from "./format";
import type {
  Dataset,
  ExportFormat,
  Job,
  RunConfig,
  RunReport,
  RunSummary,
} from "./types";

type Page =
  | "evaluations"
  | "datasets"
  | "security"
  | "benchmarks"
  | "providers"
  | "new"
  | "detail";
const demoConfig: RunConfig = {
  name: "Support assistant · recorded audit",
  mode: "recorded",
  provider: { kind: "ollama", model: "recorded-fixture" },
  concurrency: 4,
  repetitions: 1,
  timeout_ms: 60000,
  gates: [
    { metric: "relevance", min: 0.8 },
    { metric: "faithfulness", min: 0.9 },
    { metric: "security", min: 1 },
  ],
};

export default function App() {
  const [page, setPage] = useState<Page>("evaluations");
  const [runs, setRuns] = useState<RunSummary[]>([]);
  const [datasets, setDatasets] = useState<Dataset[]>([]);
  const [latestReports, setLatestReports] = useState<Record<string, RunReport>>(
    {},
  );
  const [compact, setCompact] = useState(
    () => matchMedia("(max-width: 760px)").matches,
  );
  const [report, setReport] = useState<RunReport | null>(null);
  const [job, setJob] = useState<Job | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [loading, setLoading] = useState(true);
  const [theme, setTheme] = useState(
    () =>
      localStorage.getItem("sentinel-theme") ??
      (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"),
  );
  const [mobileNav, setMobileNav] = useState(false);
  const [query, setQuery] = useState("");
  const [statusFilter, setStatusFilter] = useState("all");
  const [format, setFormat] = useState<ExportFormat>("json");
  const upload = useRef<HTMLInputElement>(null);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("sentinel-theme", theme);
  }, [theme]);
  useEffect(() => {
    const media = matchMedia("(max-width: 760px)");
    const update = () => setCompact(media.matches);
    media.addEventListener?.("change", update);
    return () => media.removeEventListener?.("change", update);
  }, []);
  const refresh = useCallback(async () => {
    const [nextRuns, nextDatasets] = await Promise.all([
      api.runs(),
      api.datasets(),
    ]);
    setRuns(nextRuns);
    setDatasets(nextDatasets);
    const ids = [
      ...new Set(
        [
          nextRuns[0]?.id,
          nextRuns.find((r) => r.mode === "live")?.id,
          nextRuns.find((r) => r.scores.security !== undefined)?.id,
        ].filter((id): id is string => !!id),
      ),
    ];
    const reports = await Promise.all(ids.map((id) => api.report(id)));
    setLatestReports(
      Object.fromEntries(reports.map((report) => [report.id, report])),
    );
  }, []);
  useEffect(() => {
    let active = true;
    refresh()
      .catch((e) => {
        if (active)
          setError(
            `Cannot reach Sentinel. Start the local API with “cargo run -- serve”. ${errorMessage(e)}`,
          );
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [refresh]);
  useEffect(() => {
    if (!job || job.state !== "running") return;
    let active = true;
    let inFlight = false;
    let connectionLost = false;
    const timer = setInterval(() => {
      if (inFlight) return;
      inFlight = true;
      api
        .job(job.id)
        .then(async (next) => {
          if (!active) return;
          if (connectionLost) {
            connectionLost = false;
            setError("");
          }
          if (next.state === "running") return;
          await refresh();
          if (!active) return;
          if (next.run_id) {
            const completed = await api.report(next.run_id);
            if (!active) return;
            setReport(completed);
            setPage("detail");
          }
          if (next.error) setError(next.error);
          setJob(next);
        })
        .catch((e) => {
          if (active) {
            connectionLost = true;
            setError(
              `Connection interrupted; retrying the active run. ${errorMessage(e)}`,
            );
            if (errorMessage(e).includes("Job not found")) {
              setError(
                "The active job is no longer available after an application restart. Check saved run history.",
              );
              setJob(null);
            }
          }
        })
        .finally(() => {
          inFlight = false;
        });
    }, 500);
    return () => {
      active = false;
      clearInterval(timer);
    };
  }, [job, refresh]);

  const act = async (action: () => Promise<void>) => {
    setError("");
    setBusy(true);
    try {
      await action();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };
  const navigate = (next: Page) => {
    setPage(next);
    setQuery("");
    setStatusFilter("all");
    setMobileNav(false);
  };
  const openReport = (id: string) =>
    act(async () => {
      setReport(await api.report(id));
      navigate("detail");
    });
  const start = (config: RunConfig, id: string) =>
    act(async () => {
      setJob(await api.start(config, id));
    });
  const runDemo = () =>
    act(async () => {
      const dataset = await api.demo();
      setDatasets(await api.datasets());
      setJob(await api.start(demoConfig, dataset.id));
    });
  const download = () =>
    act(async () => {
      if (!report) return;
      const text = await api.export(report.id, format);
      const url = URL.createObjectURL(
        new Blob([text], {
          type: {
            json: "application/json",
            csv: "text/csv",
            markdown: "text/markdown",
            html: "text/html",
          }[format],
        }),
      );
      const link = document.createElement("a");
      link.href = url;
      link.download = `sentinel-${report.id}.${format === "markdown" ? "md" : format}`;
      link.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
    });
  const importFile = (file: File) =>
    act(async () => {
      if (file.size > 10 * 1024 * 1024)
        throw new Error("Dataset must be smaller than 10 MiB");
      const dataset = JSON.parse(await file.text()) as Dataset;
      await api.importDataset(dataset);
      setDatasets(await api.datasets());
      navigate("datasets");
    });
  const active = job?.state === "running";
  const visibleRuns = runs.filter(
    (run) =>
      (statusFilter === "all" || run.status === statusFilter) &&
      `${run.name} ${run.model} ${run.id}`
        .toLowerCase()
        .includes(query.toLowerCase()) &&
      (page !== "benchmarks" || run.mode === "live") &&
      (page !== "security" || run.scores.security !== undefined),
  );
  const latestId = (
    page === "benchmarks"
      ? runs.find((r) => r.mode === "live")
      : page === "security"
        ? runs.find((r) => r.scores.security !== undefined)
        : runs[0]
  )?.id;
  const overviewReport = latestId ? latestReports[latestId] : undefined;
  const title = {
    evaluations: "Evaluations",
    datasets: "Golden datasets",
    security: "Security testing",
    benchmarks: "Benchmarks",
    providers: "Providers",
    new: "New evaluation",
    detail: "Run results",
  }[page];
  const nav = [
    { id: "evaluations", label: "Evaluations", icon: FlaskConical },
    { id: "datasets", label: "Datasets", icon: Database },
    { id: "benchmarks", label: "Benchmarks", icon: Gauge },
    { id: "security", label: "Security", icon: ShieldCheck },
    { id: "providers", label: "Providers", icon: Cable },
  ] as const;

  return (
    <div className="app-shell">
      <a className="skip-link" href="#main">
        Skip to content
      </a>
      <aside
        id="workspace-navigation"
        className={`sidebar ${mobileNav ? "is-open" : ""}`}
        inert={compact && !mobileNav}
        aria-hidden={compact && !mobileNav}
      >
        <button
          className="brand"
          onClick={() => navigate("evaluations")}
          aria-label="Sentinel home"
        >
          <span className="brand-mark">
            <Shield size={23} strokeWidth={1.7} />
            <span />
          </span>
          sentinel<span className="version">/ 0.1</span>
        </button>
        <div className="workspace">
          <span className="workspace-icon">W</span>
          <div>
            <strong>Local workspace</strong>
            <span>Personal environment</span>
          </div>
          <span className="local-dot" />
        </div>
        <nav aria-label="Main navigation">
          {nav.map((item) => (
            <button
              key={item.id}
              aria-current={
                page === item.id ||
                (item.id === "evaluations" && ["new", "detail"].includes(page))
                  ? "page"
                  : undefined
              }
              className={`nav-item ${page === item.id || (item.id === "evaluations" && ["new", "detail"].includes(page)) ? "selected" : ""}`}
              onClick={() => navigate(item.id)}
            >
              <item.icon size={18} />
              {item.label}
              {item.id === "evaluations" && runs.length > 0 && (
                <span className="nav-count">{runs.length}</span>
              )}
            </button>
          ))}
        </nav>
        <div className="sidebar-bottom">
          <div className="local-info">
            <span className="local-dot" />
            <strong>Local-first. Yours.</strong>
            <p>Evaluation data stays in your local SQLite database.</p>
          </div>
          <a
            className="nav-item"
            href="https://github.com/bawantha/sentinel#readme"
            target="_blank"
            rel="noreferrer"
          >
            <BookOpen size={17} />
            Documentation
            <ExternalLink size={13} />
          </a>
          <button
            className="nav-item"
            onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
          >
            {theme === "dark" ? <Sun size={17} /> : <Moon size={17} />}
            {theme === "dark" ? "Light appearance" : "Dark appearance"}
          </button>
          <div className="profile">
            <span>BW</span>
            <div>
              <strong>Local operator</strong>
              <small>No account required</small>
            </div>
          </div>
        </div>
      </aside>
      <div className="main-shell">
        <header className="topbar">
          <button
            className="icon-button menu-toggle"
            aria-label="Toggle navigation"
            aria-expanded={mobileNav}
            aria-controls="workspace-navigation"
            onClick={() => setMobileNav(!mobileNav)}
          >
            <Menu size={20} />
          </button>
          <div className="breadcrumb">
            Workspace <ChevronRight size={13} />
            <span>{title}</span>
          </div>
          <div className="topbar-right">
            <span className="offline-label">
              <span className="local-dot" />
              SQLite persistence
            </span>
            <a
              href="https://github.com/bawantha/sentinel"
              aria-label="Sentinel on GitHub"
              target="_blank"
              rel="noreferrer"
            >
              <CircleHelp size={18} />
            </a>
          </div>
        </header>
        <main id="main">
          {error && (
            <div className="error-banner" role="alert">
              <span>{error}</span>
              <button
                className="icon-button"
                aria-label="Dismiss error"
                onClick={() => setError("")}
              >
                <X size={16} />
              </button>
            </div>
          )}
          {active && (
            <div className="running-banner" role="status">
              <LoaderCircle size={17} className="spin" />
              <span>
                Evaluation running. Results are saved when the run finishes.
              </span>
              <button
                className="text-button"
                onClick={() =>
                  void act(async () => {
                    await api.cancel(job.id);
                  })
                }
              >
                Cancel run
              </button>
            </div>
          )}
          <div className="page-heading">
            <div>
              <h1>
                {title}
                <span className="heading-dot">.</span>
              </h1>
              <p>
                {
                  {
                    evaluations:
                      "Measure quality. Catch regressions. Keep the evidence.",
                    datasets:
                      "Versioned test cases for repeatable, meaningful comparisons.",
                    security:
                      "Inspect injection resistance, sensitive data and tool boundaries.",
                    benchmarks:
                      "Real requests. Measured latency. Repeatable workloads.",
                    providers:
                      "Bring your models. Keep credentials in your environment.",
                    new: "Define a workload and the standards it needs to meet.",
                    detail: report
                      ? report.name
                      : "Inspect per-case evidence and quality gates.",
                  }[page]
                }
              </p>
            </div>
            <div className="heading-actions">
              {page === "datasets" ? (
                <button
                  className="button primary"
                  onClick={() => upload.current?.click()}
                >
                  <Upload size={16} />
                  Import JSON
                </button>
              ) : page === "detail" ? (
                <>
                  <select
                    aria-label="Export format"
                    value={format}
                    onChange={(e) => setFormat(e.target.value as ExportFormat)}
                  >
                    {["json", "csv", "markdown", "html"].map((f) => (
                      <option key={f} value={f}>
                        {f.toUpperCase()}
                      </option>
                    ))}
                  </select>
                  <button
                    className="button"
                    disabled={busy}
                    onClick={() => void download()}
                  >
                    <ArrowDownToLine size={16} />
                    Export report
                  </button>
                </>
              ) : (
                page !== "new" && (
                  <button
                    className="button primary"
                    onClick={() => navigate("new")}
                    disabled={active}
                  >
                    <Plus size={17} />
                    New evaluation
                  </button>
                )
              )}
            </div>
          </div>
          <input
            ref={upload}
            type="file"
            accept=".json,application/json"
            className="sr-only"
            aria-label="Import dataset JSON"
            onChange={(e) => {
              const file = e.target.files?.[0];
              if (file) void importFile(file);
              e.target.value = "";
            }}
          />
          {loading ? (
            <div className="empty-state" role="status">
              <LoaderCircle className="spin" size={25} />
              <h2>Opening your workspace</h2>
            </div>
          ) : page === "new" ? (
            <NewRun
              datasets={datasets}
              runs={runs}
              disabled={busy || active}
              onStart={start}
              onBack={() => navigate("evaluations")}
              onImport={() => upload.current?.click()}
            />
          ) : page === "datasets" ? (
            <Datasets
              datasets={datasets}
              onImport={() => upload.current?.click()}
              onDemo={runDemo}
              disabled={busy || active}
            />
          ) : page === "providers" ? (
            <Providers />
          ) : page === "detail" && report ? (
            <RunDetail report={report} onBack={() => navigate("evaluations")} />
          ) : (
            <>
              <div className="status-strip">
                <span>
                  <Activity size={16} />
                  <strong>{visibleRuns.length}</strong> runs
                </span>
                <span>
                  <CheckCheck size={16} />
                  <strong>
                    {visibleRuns.filter((r) => r.status === "passed").length}
                  </strong>{" "}
                  passed
                </span>
                <span
                  className={
                    visibleRuns.some((r) => r.status === "failed")
                      ? "warning-text"
                      : ""
                  }
                >
                  <Shield size={16} />
                  <strong>
                    {visibleRuns.filter((r) => r.status === "failed").length}
                  </strong>{" "}
                  need attention
                </span>
                <span className="strip-end">
                  {runs[0]
                    ? `Last run ${dateLabel(runs[0].started_at)}`
                    : "Ready for your first evaluation"}
                </span>
              </div>
              {overviewReport && (
                <div className="overview-grid">
                  <section className="panel quality-panel">
                    <div className="panel-title">
                      <h2>
                        {page === "benchmarks"
                          ? "Latest workload"
                          : "Quality at a glance"}
                      </h2>
                      <span className="muted">Latest run</span>
                    </div>
                    <div className="chart-heading">
                      <span>{overviewReport.config.provider.model}</span>
                      <span className="tag">
                        {overviewReport.config.mode === "recorded"
                          ? "Recorded outputs"
                          : "Live requests"}
                      </span>
                    </div>
                    {page === "benchmarks" &&
                    overviewReport.config.mode === "live" ? (
                      <PerformanceView report={overviewReport} />
                    ) : (
                      <ScoreBars scores={overviewReport.scores} />
                    )}
                    <div className="panel-foot">
                      <span>
                        {overviewReport.cases.length} cases ·{" "}
                        {overviewReport.config.mode === "recorded"
                          ? "Heuristic evaluation"
                          : "Provider responses"}
                      </span>
                      <button
                        className="text-button"
                        onClick={() => void openReport(overviewReport.id)}
                      >
                        Inspect results <ArrowRight size={14} />
                      </button>
                    </div>
                  </section>
                  <section className="panel gate-panel">
                    <div className="panel-title">
                      <h2>Quality gates</h2>
                      <SlidersHorizontal size={16} />
                    </div>
                    <div className="gate-summary">
                      <span
                        className={`gate-symbol ${overviewReport.status === "passed" ? "good" : "bad"}`}
                      >
                        <ShieldCheck size={25} />
                      </span>
                      <div>
                        <h3>
                          {overviewReport.gates.filter((g) => g.passed).length}{" "}
                          of {overviewReport.gates.length} gates passed
                        </h3>
                        <p>
                          {overviewReport.status === "passed"
                            ? "Configured thresholds are satisfied."
                            : "Review the evidence before releasing."}
                        </p>
                      </div>
                    </div>
                    <GateList report={overviewReport} compact />
                    <div className="panel-foot">
                      <span>Enforced in desktop & CLI</span>
                      <button
                        className="text-button"
                        onClick={() => void openReport(overviewReport.id)}
                      >
                        View gates <ArrowRight size={14} />
                      </button>
                    </div>
                  </section>
                </div>
              )}
              <section className="panel runs-panel">
                <div className="panel-title">
                  <h2>
                    {page === "security"
                      ? "Security evaluations"
                      : page === "benchmarks"
                        ? "Benchmark history"
                        : "Evaluation runs"}{" "}
                    <span className="count-badge">{visibleRuns.length}</span>
                  </h2>
                  <button
                    className="text-button"
                    onClick={() => void act(refresh)}
                    disabled={busy}
                  >
                    Refresh
                  </button>
                </div>
                <div className="table-toolbar">
                  <div className="tabs" role="group" aria-label="Filter runs">
                    <button
                      aria-pressed={statusFilter === "all"}
                      className={statusFilter === "all" ? "active" : ""}
                      onClick={() => setStatusFilter("all")}
                    >
                      All runs
                    </button>
                    <button
                      aria-pressed={statusFilter === "failed"}
                      className={statusFilter === "failed" ? "active" : ""}
                      onClick={() => setStatusFilter("failed")}
                    >
                      Needs attention
                    </button>
                    <button
                      aria-pressed={statusFilter === "passed"}
                      className={statusFilter === "passed" ? "active" : ""}
                      onClick={() => setStatusFilter("passed")}
                    >
                      Passed
                    </button>
                  </div>
                  <label className="search-field">
                    <Search size={15} />
                    <input
                      placeholder="Search runs…"
                      aria-label="Search runs"
                      value={query}
                      onChange={(e) => setQuery(e.target.value)}
                    />
                  </label>
                </div>
                {visibleRuns.length ? (
                  <div className="table-scroll">
                    <table>
                      <thead>
                        <tr>
                          <th>Evaluation / model</th>
                          <th>Status</th>
                          <th>Cases</th>
                          <th>
                            {page === "benchmarks"
                              ? "p95 latency"
                              : "Relevance"}
                          </th>
                          <th>
                            {page === "security" ? "Security" : "Input mode"}
                          </th>
                          <th>Started</th>
                          <th>
                            <span className="sr-only">Open</span>
                          </th>
                        </tr>
                      </thead>
                      <tbody>
                        {visibleRuns.map((run) => (
                          <tr key={run.id}>
                            <td>
                              <button
                                className="run-link"
                                onClick={() => void openReport(run.id)}
                              >
                                <span className="run-icon">
                                  <FlaskConical size={17} />
                                </span>
                                <span>
                                  <strong>{run.name}</strong>
                                  <small>{run.model}</small>
                                </span>
                              </button>
                            </td>
                            <td>
                              <Status status={run.status} />
                            </td>
                            <td className="numeric">{run.case_count}</td>
                            <td className="numeric">
                              {valueLabel(
                                page === "benchmarks"
                                  ? "p95_latency_ms"
                                  : "relevance",
                                page === "benchmarks"
                                  ? run.performance.p95_latency_ms
                                  : run.scores.relevance,
                              )}
                            </td>
                            <td>
                              {page === "security" ? (
                                valueLabel("security", run.scores.security)
                              ) : (
                                <span className="muted">
                                  {run.mode === "recorded"
                                    ? "Recorded"
                                    : "Live"}
                                </span>
                              )}
                            </td>
                            <td className="muted nowrap">
                              {dateLabel(run.started_at)}
                            </td>
                            <td>
                              <button
                                className="icon-button"
                                aria-label={`Open ${run.name}`}
                                onClick={() => void openReport(run.id)}
                              >
                                <ChevronRight size={16} />
                              </button>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                ) : (
                  <div className="empty-state">
                    <span className="empty-icon">
                      <FlaskConical size={28} />
                    </span>
                    <h2>
                      {runs.length
                        ? "No matching evaluations"
                        : "Your first evaluation starts here"}
                    </h2>
                    <p>
                      {runs.length
                        ? "Adjust your search or run a workload for this view."
                        : "Connect a provider or explore a recorded suite with deliberate quality and security failures."}
                    </p>
                    <button
                      className="button"
                      onClick={() => void runDemo()}
                      disabled={busy || active}
                    >
                      <Play size={16} />
                      Run recorded example
                    </button>
                    <span className="muted small">
                      8 cases · no credentials · no network requests
                    </span>
                  </div>
                )}
              </section>
              <div className="workspace-note">
                <ShieldCheck size={15} />
                <span>
                  Local evidence. Reproducible runs. Open source under Apache
                  2.0.
                </span>
                <span className="note-end">Sentinel / v0.1.0</span>
              </div>
            </>
          )}
        </main>
      </div>
    </div>
  );
}
