# Security policy

Please do not publish credentials or private model outputs in issues. For a security
issue, use GitHub private vulnerability reporting on the repository when enabled;
otherwise contact the repository owner privately through their GitHub profile.

This initial release is intended for a trusted local operator. The development API
is loopback-only and should not be exposed on a public interface or reverse proxy.
Sentinel does not execute tool calls from model responses. Permission validation
checks observed names against policy; it does not provide an agent sandbox.

Evaluation content is persisted as evidence. A PII finding can therefore mean PII is
present in the local database/report. Use synthetic security fixtures and handle
sensitive evidence according to your own retention rules.

Secret values are read from environment variables only at request time. Do not put
secrets in prompts, model IDs, base URLs, dataset names, report paths or system
prompts. Sentinel rejects embedded URL credentials and will not echo upstream error
bodies. Model responses remain untrusted content in the UI and exports.
