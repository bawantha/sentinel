# Contributing

Use a current stable Rust toolchain and Node 22.12+ / 24+. Install frontend
dependencies with `npm ci`. Run the checks in the README before proposing a change.
The engine and transport tests use local fixtures, not cloud credentials.

Keep domain contracts independent of UI frameworks. Prefer provider/repository ports
for new integrations. A new metric must document its formula, applicability,
direction, missing-data behavior and limitations, with tests at its boundaries.
Provider changes need request/response fixtures, including a malformed/error case.
UI changes should support both themes, keyboard navigation and compact windows.

Never add real credentials, private datasets, database files or evaluation reports
containing customer data. Use synthetic examples. The standard gitignore covers
local stores, environment files and exports. Add a migration when changing SQLite
storage semantics and consider existing report compatibility.

Open an issue for major architectural changes. Pull requests should explain the
observable change and include the relevant test evidence. Contributions are
licensed under Apache 2.0, consistent with the project license.
