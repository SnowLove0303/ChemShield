## ADDED Requirements

### Requirement: Desktop Settings Modal Trigger and Internal Navigation Isolation
In Desktop runtime (`!isWebOnlyMode()`), the workspace top bar SHALL provide a **"设置"** trigger opening an independent modal dialog (`SettingsModal`) containing an extensible internal navigation bar (starting with **"Web 服务"**). In Web screening runtime (`isWebOnlyMode() === true`), neither the Settings trigger nor the Settings modal SHALL be rendered.

#### Scenario: User opens Settings modal in Desktop without exposing it in Web
- **GIVEN** the user opens Desktop `ChemShield.exe`
- **WHEN** clicking the **"设置"** button in the top right slot
- **THEN** the independent Settings modal opens with an internal navigation bar selecting **"Web 服务"** by default, while browser Web visitors never see the trigger or modal
