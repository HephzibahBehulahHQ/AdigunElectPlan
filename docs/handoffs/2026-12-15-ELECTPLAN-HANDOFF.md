# AdigunElectPlan handoff — owner-requested stop

Saved: 2026-12-15 06:27 UTC. Owner requested pushing all work, publishing what can be released, a handoff, and stopping until later. Do not resume implementation or publishing until the owner returns. Do not cancel existing integration checks or releases. No implementation changes were discarded.

## Repositories and independence

- Product: AdigunElectPlan, https://github.com/HephzibahBehulahHQ/AdigunElectPlan
- Live: https://adigunelectplan.hephzibahbehulah.com/
- Studio route: /#studio; native iframe /studio/.
- Native source: nilres/OpenECraft, pinned 10d038a154ef8fba2be48c95fdcb4b24cfd72364.
- Follow locally adopted HB Brand Rules. No runtime dependency on brand or sibling repositories. Spice and PanelMaster remain paused and untouched.

## Pushed implementation and live state

All implementation work is pushed; the implementation working tree was clean before writing this handoff.

- Main/live: f3d9715e17c72b892028709a171ff17f1264dc84. Served release.json rechecked at handoff time. Own replacement landing is live with actual editor captures, searchable 734-record manufacturer catalogue, four shell languages and hover language/theme controls.
- Live native payload remains the original complete 0.1.6 distribution, source 1534b6119ed3fc464086ffbf999977f2e9b9a760. release.json correctly says native_engine_modified=false. The corrected native Studio below is NOT live.
- PR5: feat/native-product-identity, ad304691d11241d9b569416ee1c4f55a541ecd8b; base main. Native identity, own destinations, full native build/test gates, preserved workflow path checks and sorted imported catalogues.
- PR6: feat/native-yo-pcm, latest short commit 5a7314b; base PR5. Actual native Yoruba/Pidgin, licensed Yoruba font and PDF support, language/theme synchronization without project reload, 22-language retained source navigation/routing.
- PR8: feat/native-floating-workspace, 9133924d2e9ec9c0a96382f1076db9e980e88cb9; base PR6. Contains all preceding implementation and fixes. Main implementation checkpoint to resume from.
- Handoff is on a separate handoff branch based on PR8, to avoid starting another full native CI build merely for this document.

## Native candidate implementation

- Genuine Rust/WebAssembly editor retained: components, connectivity, project formats, examples, reports, 3D/model functions and local saving. No imitation editor.
- Public static UI translations display AdigunElectPlan; upstream promotional GitHub/support/update destinations replaced with own destinations. Copyright notices, source provenance and shipped licences retained. User-authored project text is not globally rewritten.
- Existing native commands wired into named hover menu shells and movable native toolbar. Native panes become overlay edge drawers; actual Properties opens from selected objects. Original dock/pin/window arrangements remain available. Inspector bounds avoid measured toolbar bounds. Narrow toolbar scrolls within its bounds.
- HB navy/cyan/light shell palette. Project paper, wires, model materials, physical dimensions and export geometry retain native semantics.
- Genuine native account popup uses the existing real client/session and configurable server. No fake login, account or backend. Native command search opens the real demo.
- Bundled manufacturer catalogue is installed only after actual IndexedDB restoration, adding missing records without overwriting user edits. Generated native models are not claimed to be manufacturer-certified CAD.
- Fixed overlay navigator clipboard shortcuts with dedicated open/closed regression coverage; retained docked tests explicitly choose the docked arrangement.
- Computed title-block software field is AdigunElectPlan; shell loading status remains truthful after language changes.

## Verification and release blockers

Latest PR8 run: https://github.com/HephzibahBehulahHQ/AdigunElectPlan/actions/runs/49459376110

- native-web: SUCCESS, job 152252352973 (Wasm Clippy and actual Trunk release build).
- package: SUCCESS, job 152262892832 (source audit, real native distribution packaging and Playwright acceptance).
- native-tests: FAILURE, job 152252353397. All-targets Clippy after the test step completed successfully. Full workspace tests now use --no-fail-fast, so all failures are collected without permitting deployment.
- deploy: SKIPPED because native-tests failed. No deployment gate was bypassed; no failed candidate was merged.

Five remaining failed assertions:

1. crates/openecraft-site/src/symbols/tests.rs:162, every_symbol_page_has_a_title_and_a_description_search_engines_show_whole. The longer product name causes two German symbol titles to shorten identically: "Sicherungstrennschalter mit Motorschutzschalter… – AdigunElectPlan". Keep unique titles and the 70-character limit; use a stable distinguishing symbol identifier when shortening. Do not remove the uniqueness assertion.
2. website/src/pages/tests.rs:250, the_pages_the_build_writes_have_the_frame_of_these. Generated footer disclaimers use AdigunElectPlan via native translation presentation; retained hand-written source footer disclaimers still use OpenECraft. Align source presentation while retaining actual legal copyright/credit, rather than weakening frame comparison. This retained website source is not our deployed landing.
3. website/src/seo/tests.rs:186, an_address_without_a_page_gets_one_in_the_language_of_the_browser. Test still expects the old two-letter-only 404 shell loop; actual script now includes a three-letter pcm glob. Update the assertion to verify both supported globs.
4. website/src/pages/tests.rs:195, the_build_writes_every_page_in_every_language. Test expects old nginx two-letter regex; actual routing correctly supports 2–3 letters. Update the expected pattern, retaining routing coverage.
5. website/src/studio/tests.rs:350, the_still_picture_of_the_page_is_the_first_sheet_of_the_demo. website/sheet.svg is stale after supplied demo metadata/software identity changes. Regenerate with the real exporter: cargo run -p openecraft-website -- sheet > website/sheet.svg, preserving the original in the fork archive and recording its new hash. Do not substitute a drawn approximation.

PR5 run 49443813211 was cancelled externally; this session did not cancel it. A targeted rerun was requested; the rerun was also later reported cancelled. Native-web succeeded, but PR5 is not fully green. Do not infer completion. PR6 has an updated pushed revision after its earlier locale/navigation failures. Check each current head before merging.

Browser acceptance proves actual native startup, real F3 command search opening Demo conveyor, correct native product title, four shell-to-native language changes, native theme changes and mounted project retention through shell navigation; desktop/mobile shell controls and WAGO record dimensions are checked too. Captures confirmed corrected title-block software and ready status. Further manual/automated acceptance remains for native hover submenu closure/Escape, inspector editing, blank/new versus examples, local save/reopen, real placement/3D/export and quantitative unobstructed canvas coverage. Do not claim those broader workflows are all verified from one screenshot.

## Preservation and local limits

- scripts/adigun/audit_source.py verifies all 2,655 original files against UPSTREAM.json, including original copies of modified files under docs/upstream/source/. FORK_CHANGES.json records current SHA256 and reason for every original source modification. Audit passed at handoff.
- Original upstream workflows remain byte-preserved under docs/upstream/workflows/, not active upstream deployment workflows.
- During stacked merges preserve the union of fork records. For overlapping files choose the hash matching the actual merged file and the corresponding parent/child reason. Never blindly let stale child metadata override newer parent source. Audit before pushing.
- Disk is nearly full; do not launch a full local Cargo build or delete sibling/user work. Only this session's derived temporary files may be cleaned. Full builds run on GitHub.
- Keep cancel-in-progress:false. Never cancel concurrent checks/releases started by another agent or earlier in this session.

## Hosting limits

No independent online parts/project server host is configured. Local built-ins, bundled catalogue, native editing, examples, 3D and device saving do not require that service. Online accounts, shared parts uploads and cloud project collaboration need a real backend. Cloudflare can front a hosted Rust backend; Workers require adaptation. Do not claim the unhosted /parts endpoint or online sign-in is operational.

## Resume procedure

1. Wait for owner to resume. Fetch latest main and all three PR heads; preserve any new work.
2. Fix the five listed assertions/source artifacts in small coherent changes; keep real exporter, format, model, glyph, workflow and browser tests intact.
3. Run source audit and relevant checks; push progressively. Full workspace tests + native/Wasm Clippy + actual native build + packaged browser checks must be green.
4. Merge PR5, retarget PR6 to main and merge after its current checks; then retarget PR8 to main and merge after current checks. Preserve features/manifests in conflict resolution. If choosing a consolidated integration PR instead, retain all commits and green acceptance; do not discard stacked work.
5. Verify actual Pages deployment, served release.json/source hashes and actual native workflows. Do not report the candidate live merely because a branch build or artifact exists.
6. Update status documentation and report actual live commit plus any remaining hosting/account limits.

## Latest owner-requested pause

The owner briefly resumed the five-failure repair, then explicitly requested another push/handoff/stop before implementation edits were made. The implementation branch remains clean at 9133924d2e9ec9c0a96382f1076db9e980e88cb9, confirmed equal to origin/feat/native-floating-workspace. No new product change or deployment is claimed.

Read-only investigation confirmed:

- The symbol-page title builder in crates/openecraft-site/src/symbols.rs already distinguishes equal translated labels before shortening, but frame::title can erase that distinction. Preserve a stable def.key suffix inside the 70-character budget when the full title is shortened; keep the existing exhaustive uniqueness test.
- The retained website footer comparison is exact. If changing the two static footer disclaimers to AdigunElectPlan, keep website/src/texts.rs and required translation catalogues consistent with the new English keys; preserve the old keys needed by native callers, copyright and original provenance. Do not mask the failure with normalization that allows mismatched footers.
- The two routing assertions still expect old two-letter patterns; actual installer/docker/website.conf and website-site.sh support yo and pcm already. Assert the real two/three-letter patterns and both 404 globs.
- The stale website/sheet.svg is 28 KB; its Company, Creator and Software text differs from current supplied-demo metadata. Verify against the real first_sheet exporter, preserving geometry and the original source copy. Do not substitute an illustration.
- Root filesystem has only about 4 MB free. A proposed isolated temporary build directory under /tmp/codex-daemon-1000 was denied by filesystem permissions and was not created. Do not treat system daemon directories as available build space. No privileges were escalated and no user/sibling files were deleted. Native builds must use existing CI or another properly provisioned build area.

All original implementation, branches and CI evidence remain preserved. No checks/releases were cancelled. Merge/deployment remain blocked by the five listed failing tests. Wait for the owner's next explicit resume instruction.
