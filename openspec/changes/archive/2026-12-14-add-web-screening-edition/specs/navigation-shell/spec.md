## ADDED Requirements

### Requirement: Stateless Web Screening Shell Isolation
When running in Web edition runtime (`!isTauri() || VITE_APP_MODE === "web"`), the application SHALL expose ONLY the CAS Input & Compliance Report workflow (`CAS 输入与核查报告`) and SHALL omit sidebar/navigation access to Project Records (`records`), Regulation Library Manager (`regulations`), Enterprise Docs (`enterprise-docs`), CAS Lookup (`cas-lookup`), Desktop Updater (`UpdateCenterModal`), and project archiving controls.

#### Scenario: Browser visitor opens Web edition
- **GIVEN** the production Web bundle served by `chemshield_api serve --web-dir dist-web`
- **WHEN** a user visits the Web portal root URL in a browser
- **THEN** only the CAS screening workspace (`ChemShield` Web screening header + CAS input/batch/file parser + regulation/scenario picker + compliance report & export) is rendered, and no desktop-only tabs or project archive actions appear
