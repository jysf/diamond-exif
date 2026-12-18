---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-178
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-062

project:
  id: PROJ-001
  stage: STAGE-020
repo:
  id: diamond-exif

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                 # completed | blocked | rejected
  agent: claude-opus-5-5                   # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                 # verify handoffs: approved | punch-list | rejected
  basis: agent-result                   # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 211118               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 29
  branch: chore/spec-062-heic-read-parity
  pr: 108
  completed_at: 2026-12-17             # YYYY-MM-DD
  notes: "Verify round 3 cost from the harness agent result (final task notification): 211,118 subagent tokens, 85 tool uses, 1,696,525 ms (29 min, rounded up). Punch list: 1 L (seven more families outside items read by ExifTool, uncounted), 2 S. estimated_usd left null."                   # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-17
---

# HANDOFF-178: HEIC read parity against ExifTool (SPEC-062) (verify, round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 to an independent `claude-opus-5-5` (verifier) for **verify round 3**. You did not design or build this, and you ran neither earlier round. Review it cold and check every claim against git, disk and live ExifTool 13.55 yourself. You make no code changes, and you return exactly one verdict.

**History.**
- **Round 1** (HANDOFF-174) found XMP outside items, the top-level `uuid` and `moov/udta/XMP_`. jysf made that SPEC-067.
- **Round 2** (HANDOFF-176) found QuickTime `©xyz` GPS and `moov/trak/udta/XMP_`. jysf widened SPEC-067 to every place outside items where ExifTool reads XMP or GPS, still before SPEC-063.
- In this spec those shapes are pinned as named uncounted exceptions, each beside the spec that removes it.
- **Fix round 2** (HANDOFF-177): red `ac96ce4b` and `4607c54b`, green `06d7caf3`, handback `2106a130`. It:
  - added three shapes (`moov-udta-gps-coordinates`, `moov-udta-meta-ilst-gps-coordinates` and `moov-trak-udta-xmp`) to the `UNCOUNTED` table, which now counts `(28, 10)`;
  - closed mutant F′ with an "ours `None`, ExifTool `Some`" perturb arm;
  - reworded the `idat` collision (layout, not version) and added `exif-iloc-v1-idat-two-boxes-23`.

- **PR #108**, branch `chore/spec-062-heic-read-parity`. The tip is the commit after `2106a130` that carries this handoff.

## Context the Receiving Agent Needs

### Read
1. **The spec,** with "Changed at the verify (2026-12-17)" and its "Verify round 2" subsection.
2. **The `## Handback` sections** of HANDOFF-176 and HANDOFF-177. Read HANDOFF-174's for the earlier history.
3. **DEC-026's amendment of 2026-12-17,** DEC-025's walker-containers bullet, and **SPEC-067's frame** (widened).

### What to check
1. **Fix round 2 is correct:**
   - The three shapes are re-measured live.
   - The pins are exact, and `UNCOUNTED` allows exactly the named fixtures.
   - Mutants F, F′ and G each fail the perturb test.
   - The `idat` wording matches the measurements, including the new v1 23-byte fixture.
2. **The class is closed, which is the main task.** Rounds 1 and 2 each found a new place outside items where ExifTool reads metadata and we count nothing. Those places are now SPEC-067's scope. Your job here is to find whether any place remains that is neither agreeing nor pinned.
   - Survey `moov` and `uuid` systematically: `udta`, `meta` and `ilst` atoms; `trak` children; `keys`/`mdta`; `©mak`, `©mod`, `©day`, `©xyz`, `©too`, `©swr` and `©cmt`; Apple `mdta` location keys; and `uuid` with known UUIDs (XMP, PROF, Canon, Sony).
   - **Report any place where ExifTool fills one of the 22 compared selectors** while we count nothing. That is a punch item: a pin here, SPEC-067's scope there.
   - **Report other privacy-relevant fields** ExifTool reads there that the 22 selectors do not compare, such as QuickTime Make, Model and dates. Do not count these as SPEC-062 failures. List them for SPEC-067's design survey.
3. **Nothing else moved.**
   - `git diff --stat 7731481e -- tests/oracle-fixtures` shows only the 4 new records and `heic-warnings.txt`.
   - `git diff --stat origin/main -- src fuzz` is empty.
   - `just oracle-record` is idempotent.
   - No `#[allow]`.
4. **Parity, re-run live** on all fixtures and the 218 seeds.
5. **Gates at the tip:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`;
   - `gh pr checks 108`.

### Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 30; exec @ARGV' --`.
- `sips` may be used in scratch only.
- Prefer perl over BSD `sed` for mutants, and confirm each mutant took.
- Scratch work goes under `/private/tmp/claude-501/spec062-verify3/`, in a clean clone with its own `CARGO_TARGET_DIR`. Earlier rounds' tools are under `/private/tmp/claude-501/spec062-verify/` and `spec062-verify2/`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Put the survey for SPEC-067 under its own heading.

## Out of Scope

- Locating anything outside items (SPEC-067).
- The next-IFD rule (SPEC-066).
- Mutated-copy red-proofs (SPEC-065).
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-062-heic-read-parity`, PR #108 (https://github.com/jysf/diamond-exif/pull/108). Not merged, and auto-merge is not enabled.
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** Fix round 2 is correct as written, and every gate is green. **The class is not closed.** ExifTool fills compared selectors from at least seven more families of places outside the items, and in each one `unread_items() == 0` (item 1). Two wording items remain (items 2 and 3).
- **For `verify`:** ⚠ **PUNCH LIST** (1 L, 2 S), verified at `8cead98a`.

Scratch work is under `/private/tmp/claude-501/spec062-verify3/`:
- `repo/` (clone, `CARGO_TARGET_DIR=target/`) holds probes and mutants;
- `gate/` (`target-gate/`) holds the gates.

Tools:
- Builders are `tools/s3.py` to `s6.py`, on top of round 2's `vb.py`. Outputs are in `p1/` to `p6/`.
- `tools/et.sh` runs the record command. `tools/probe.sh` runs a scratch `tests/zz_probe.rs` (fresh ExifTool against `read_with`, 22 selectors, `unread_items()`).
- `tests/zz_dump.rs` writes the branch's own 69 fixtures to `fx/`.

Every ExifTool call ran under `perl -e 'alarm 30; exec @ARGV' --` and never with `-m`. Every mutant was formed with perl, confirmed by `git diff --stat`, and reverted with `git checkout`. `git status` showed only the two scratch test files after each. No code change was made on the branch.

### Punch list

1. **(L) The class is not closed. ExifTool 13.55 fills compared selectors from seven more families of places outside the items, and in each one we count nothing.**

   Every shape below is `ftyp heic` plus a valid `meta` (an `hvc1` item only) plus the extra box, then `mdat`, unless it says otherwise. ExifTool reports `FileType` HEIC on all of them. Our side is no block, no region, `unread_items() == 0`, no issue. The probe tags each one `LESS-UNCOUNTED`.

   - **a. A TIFF under `moov` fills all 20 Exif selectors.** This is the most serious family, because it reaches IFD0, ExifIFD and GPS.
     - **`moov/uuid` with Canon's UUID `85C0B687-820F-11E0-8111-F4CE462B6A48`:**
       - holding `CMT1` (a TIFF): 20 of 20, before or after `meta` (`g01`, `c02`, `c03`);
       - `CMT4` alone: nothing;
       - the same `uuid` at top level or in `moov/trak`: nothing. That is why round 1's top-level Canon shape agreed.
     - **`moov/udta/RMKN` (raw TIFF):** 20 of 20, before or after `meta` (`g03`, `r02`, `u-RMKN-tiff`).
     - **`moov/udta/SIGM` (raw TIFF):** 20 of 20 (`u-SIGM-tiff`).
     - **`moov/udta/MVTG` with an 8-byte header before the TIFF:** the 10 IFD0 selectors (`p4/MVTG-08-*`).
     - **`moov/trak/udta/RMKN`:** 18. GPS lands in `Track1`, so there is no Composite (`r01`).
     - **With a real Exif item as well** (`sips-full-ii.heic` with `moov/udta/RMKN` or Canon `moov/uuid` appended, Make changed): ExifTool's single value is the outside one. `IFD0:Make ours=DiamondCam theirs=OtherCamXY`, `unread_items() == 0` (`p6/`). So we report a wrong value, not only a missing one.
     - **Not read** (with raw TIFF, an `Exif\0\0` header or a JPEG): `QVMI`, `LEIC`, `PANA`, `MMA0`/`MMA1`, `TAGS`, `NCDT/NCTG`, `PENT`/`PXMN` (maker tables only), `Xtra`, `CNOP`, `FFMV`, `INFO`, `smta`, `@sec`, `DcMD`, `RICO`, `CNTH`, `nail`, `Exif`/`EXIF`/`exif`, a top-level `Exif` box, top-level `skip/CMT1`.
   - **b. Apple `mdta` keys `com.apple.quicktime.location.ISO6709` fill `Composite:GPSLatitude` and `GPSLongitude`.** They are read in:
     - `moov/meta` as a QuickTime (non-full) box, with or without `hdlr`, before or after `meta` (`e01`, `e05`, `e06`, `m06`);
     - `moov/udta/meta` as a full box (`m04`);
     - `moov/trak/meta` (`e04`, as `Track1Keys`, and the Composite still fills);
     - `moov/meco/meta` and a top-level `meco/meta` (`m01`, `m05`);
     - `moof/meta` (`m02`);
     - **`keys` + `ilst` inside the HEIC's own top-level `meta`**, beside `iinf` (`p3/t01`, `t03`). That is inside the box the walker already enters.

     Round 2's "neither tool reads `moov/meta` keys" was a full-box `moov/meta`. Re-measured: a full-box `moov/meta` is not read (`e02`), and a plain one is.
   - **c. ItemList `©xyz` (a `data` atom) fills the Composite GPS pair.** It is read in a plain `moov/meta` (`d03`), a plain `moov/trak/meta` (`m03`) and the HEIC's own `meta` (`t02`). A full-box `moov/meta` is not read (`d02`), which is round 2's "neither".
   - **d. `moov/udta/@xyz`** (the bare ISO 6709 string) fills the Composite GPS pair (`t04`). With the `©xyz` length/language prefix it fills `Composite:GPSLatitude` with a garbage string (`a04`).
   - **e. `moov/udta/loci`** (3GPP location) fills `Composite:GPSLatitude` 37.4175 and `GPSLongitude` -122.09999, and also `GPSAltitude` (`a05`).
   - **f. `moov/trak/uuid` with the SphericalVideoXML UUID `FFCC8263-F855-4A93-8814-587A02521FDD`** holding XMP fills `XMP-xmp:CreatorTool` (`m08`). Round 2's "neither" for `moov/trak/uuid` used the XMP UUID.
   - **g.** The probe sees no new LESS shape on the ICC selector. A `colr`/`prof` in `moov/trak/.../stsd/hvc1`, a top-level `colr` and `udta/iicc` all agree (`i01`–`i03`).

   **Fix.** jysf decides the scope.
   - **Here (S per family):**
     - Add one fixture per family to `tests/support/oracle_heic.rs` `shapes()`, beside `moov-udta-gps-coordinates` (line 673). Suggested names:
       - `moov-uuid-canon-cmt1`;
       - `moov-udta-rmkn-tiff`;
       - `moov-meta-keys-location`;
       - `meta-keys-ilst-location` (the HEIC's own `meta`);
       - `moov-meta-ilst-gps-coordinates`;
       - `moov-udta-loci`;
       - `moov-udta-at-xyz`;
       - `moov-trak-uuid-spherical-xmp`.
     - Record them.
     - Pin a and the 20 selectors under a new question id, for example `heic-quicktime-exif-outside-items`. Pin b–e under `heic-quicktime-gps-outside-items`, and f under `heic-xmp-outside-items`.
     - Add them to `UNCOUNTED` (`tests/heic_oracle.rs:943`) and update the count at `:1152`.
   - **SPEC-067:**
     - Widen the frame (`specs/SPEC-067-…-m.md:105`) to Apple keys, ItemList, `loci`, `@xyz`, `meco`/`moof`, the HEIC `meta`'s own `keys`/`ilst`, the spherical `trak/uuid`, and the TIFF-bearing atoms.
     - **Its Non-Goal (line 118) excludes "Canon CR3 `uuid` boxes … format dispatch for SPEC-063".** ExifTool reads Canon `moov/uuid` CMT1 in a file it calls HEIC, so that Non-Goal leaves a 20-selector read-less hole in HEIC. Either drop it, or name a spec that covers it before SPEC-063.
   - **DEC-026:204** gains a bullet for each family. The "measured to agree" list at `:203` loses `moov/trak/uuid` unless it says "with the XMP UUID".

2. **(S) `guidance/questions.yaml` `heic-exiftool-idat-address-collision` is still partly stale.**
   - Line 2156 says the v1 control is "the same layout with iloc v1". Lines 2161–2162 say it is not the same layout. Make it "the same 17-byte first idat with iloc v1 (a layout control)".
   - Lines 2165–2166 name the test `iloc_v2_two_idat_boxes_reads_more_and_its_v1_control_agrees`. That test is now `the_idat_collision_depends_on_the_layout_and_its_v1_17_byte_control_agrees` (`tests/heic_oracle.rs:1552`).

3. **(S, nit) DEC-026:203** says "SPEC-062 pins the two shapes as a named exception". There are three XMP shapes now (uuid, `moov/udta`, `moov/trak/udta`). Make it "pins the shapes as named exceptions".

### Evidence by check

**1. Fix round 2 is correct.**
- **Live re-measurement of the three shapes, `fx/`:**
  - The branch's own bytes give the same `-T -n -s3` line as the committed record:
    - `moov-udta-gps-coordinates` and `moov-udta-meta-ilst-gps-coordinates`: `37.4175 -122.1`;
    - `moov-trak-udta-xmp`: `DiamondTool`.
  - Stderr is empty.
  - The probe gives `LESS-UNCOUNTED`, `unread=0`, on exactly those selectors.
- **The `UNCOUNTED` table** (`tests/heic_oracle.rs:943`) names exactly the six fixtures the live probe finds `LESS-UNCOUNTED` among all 69:
  - 48 AGREE;
  - 13 MORE;
  - 2 LESS-counted (`17-items-gps-last`, `extent-twice`, both `unread=1`);
  - 6 LESS-UNCOUNTED.
- **Mutants on the table:**
  - Removing `heic-moov-trak-udta-xmp`: the reads-less test and `xmp_outside_…` go red (47 passed, 2 failed).
  - Adding `heic-exif-17-items-gps-last`: the reads-less test goes red (48 passed, 1 failed).
- **Mutants F, F′ and G.** Each one, re-formed on `tests/support/oracle.rs`, fails only `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture` (48 passed, 1 failed):
  - **F:** `EXIF_ANY` without `&& m.theirs.is_none()`.
  - **F′:** `EXIF_UNREAD` without `m.ours.is_none() &&`. It fails at the new arm: `heic-exif-extent-twice IFD0:ImageWidth (ours absent, ExifTool's present: ours set)`.
  - **G:** the pin `diff` replaced by `let _ = (s, p);`.
- **The `idat` collision:**
  - The fixtures are what their names say:
    - `heic-exif-iloc-v1-idat-two-boxes-23`: `iloc` v1, idat payloads `[23, 482]`;
    - `-v1-idat-two-boxes`: v1, `[17, 482]`;
    - `-v2-idat-two-boxes`: v2, `[17, 482]`.
  - Live, the v1-23 file prints exactly the 10 IFD0 selectors and the 2 GPS ones, and warns "ExifIFD pointer references previous EXIF directory". That equals the record.
  - The DEC-026 amendment's wording now matches. The question's wording does not quite match (item 2).

**2. The class is closed?** No: see item 1. About 120 shapes were built and run (`p1/`–`p6/`), each with `-a -G1 -s -n` and with the 22-selector command.

The survey started from ExifTool's documented subdirectory map for the QuickTime Main, Movie, Track, UserData, Meta and Keys tables (exiftool.org TagNames, read as documentation; no source was read). It ran every container there that can carry EXIF, XMP, GPS or ICC.

**3. Nothing else moved.**
- `git diff --stat 7731481e -- tests/oracle-fixtures` shows 5 files (+19 −1): the 4 new records and `heic-warnings.txt`.
- `git diff --stat origin/main...HEAD -- src fuzz Cargo.toml Cargo.lock` is empty.
- No added line in the PR diff introduces an `#[allow]`; the only matches are prose. `just lint-no-allow` exits 0.
- `just oracle-record` was run twice in `gate/`. Both exited 0, with `git status` clean after each.

**4. Parity, live.**
- **Fixtures:** see check 1. 69 fixtures; the only uncounted reads-less are the named six.
- **Seeds (218):** 137 agree on all 22, and 78 differ only on XMP/ICC presence, which is not compared for seeds. 3 are LESS-counted (`v5`, `v7`, `v8`, `unread=1`). On the 20 Exif selectors, exactly the spec's 8 differ: `s10` ×2, `z4`, `z6`, `z8`, `v5`, `v7` and `v8`. No seed is `LESS-UNCOUNTED`.

**5. Gates at `8cead98a`** (`gate/`):
- `just lint` 0;
- `just lint-fuzz` 0, tree clean after;
- `cargo fmt --check` 0;
- `cargo +stable clippy --all-targets -- -D warnings` 0;
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` 0: 58 binaries, 2,172 passed, 0 failed, 31 ignored, 0 `SKIP`;
- `just validate` 0 (64 artifacts, 295 parse);
- `just cost-audit` 0;
- `just forbid-unsafe` 0;
- `gh pr checks 108`: 29 of 29 pass, including `rust / test (with pinned ExifTool, oracle REQUIRED)`. PR MERGEABLE.

### Survey for SPEC-067's design (privacy-relevant fields outside the 22 selectors)

These are not SPEC-062 failures. They are what ExifTool 13.55 reads in a HEIC outside the items (`-a -G1`), for SPEC-067 to decide on.

- **`moov/udta` `©` strings (`UserData`):**
  - `©mak` Make, `©mod` Model;
  - `©day` ContentCreateDate;
  - `©too` Encoder, `©swr` SoftwareVersion;
  - `©cmt` Comment, `©ART` Artist, `©nam` Title, `©inf` Information, `©cpy` Copyright;
  - `©des`/`©aut` (as `UserData_des`/`_aut`).

  `©xyz` and `@xyz` give GPSCoordinates.
- **`moov/udta`, 3GPP full-box strings:** `auth` Author, `cprt` Copyright, `titl` Title, `dscp` Description, `kywd` Keywords. `loci` gives LocationInformation (name, role, lat/lon/alt, body, notes).
- **`moov/udta`, plain camera atoms:**
  - `manu`/`modl`/`cmnm`/`CNMN` Make/Model;
  - `date` DateTimeOriginal;
  - `slno`/`SNum` SerialNumber, `LENS` LensSerialNumber, `CAME` SerialNumberHash;
  - `FIRM`/`info` FirmwareVersion;
  - **`finm` OriginalFileName and `fsid` OriginalFilePath** (a user path).
- **Maker tables in `moov/udta`** read Make/Model-like fields in their own groups: `PENT`/`PXMN` (Pentax), `MMA0`/`MMA1` (Minolta), `FFMV`/`MVTG` (FujiFilm), `INFO`/`smta`/`@sec` (Samsung), `PANA`/`LEIC` (Panasonic), `NCDT` (Nikon).
- **`moov/udta/meta/ilst` (`ItemList`):** ContentCreateDate, Encoder, Artist, Comment, Title, Author, Copyright, **Owner**, and `©mak`/`©mod`/`©swr` (as `UserData_mak`/`_mod`/`_swr`).
- **Apple keys (`Keys`, `Track1Keys`):** GPSCoordinates, Make, Model, Software, CreationDate, LocationName, Author. The Keys table also lists location.accuracy/body/date/note/role, detected-face bounds and IDs, `com.android.manufacturer`/`model`, and `xiaomi.exifInfo`. They are read wherever item 1b lists, including the HEIC's own `meta`. A `com.apple.quicktime.xmp` key shows the raw packet as `Keys:Xmp`, but it does not fill `XMP-xmp:CreatorTool`.
- **`moov/mvhd`:** QuickTime CreateDate/ModifyDate. **Top-level `IDIT`:** QuickTime DateTimeOriginal. The `tkhd`/`mdhd` dates are the same kind (not separately built).
- **`trak` variants** (`Track1UserData`, `Track1Keys`, `Track1`) mirror all of the above. `trak/udta/©xyz` gives a raw `Track1GPSCoordinates` with no Composite. `trak/meta` keys do fill the Composite.
- **XMP-exif GPS-only packets** (top-level `uuid`, `moov/udta/XMP_`) give `XMP-exif:GPSLatitude`/`GPSLongitude` but no `Composite:GPSLatitude` (`x03`, `x04`). Round 2's note stands: test them directly.
- **Coexistence:** with an Exif item and an outside TIFF (item 1a), ExifTool's IFD0 value is the outside one. SPEC-067 must pin which value it keeps, not only presence.
- **Read only with `-ee` (not by the comparator):** `moov/gps `, `udat`, `GPS ` and the `camm`/`gpmd` streams. Without `-ee` ExifTool prints nothing for them (`h02`).

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the harness agent result; I do not estimate it.
- **Estimated USD:** null
- **Duration (minutes):** null (not estimated)
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none. Item 1 needs jysf's scope choice, then a DEC-025/026 amendment.
- **Deviations from spec:** none in the build.
- **Follow-up work identified:**
  - SPEC-067's frame and Non-Goals (item 1).
  - Whether TIFF-bearing QuickTime atoms (Canon `moov/uuid`, `RMKN`, `SIGM`, `MVTG`) belong in SPEC-067 or in a spec of their own before SPEC-063.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   - Nothing blocking. Earlier rounds' "neither tool reads" entries were sometimes a builder choice (a full-box `meta` where QuickTime uses a plain one, or the XMP UUID where ExifTool expects another). Each needed re-measuring with the other layout.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   - SPEC-067's Non-Goal about Canon `uuid` boxes assumes ExifTool reads them only in CR3. It reads `moov/uuid` CMT1 in a HEIC.
3. **If you did this task again, what would you do differently?**
   - Start from ExifTool's documented subdirectory map (the TagNames tables) rather than from atom names already known. That map is what found the TIFF-bearing atoms and the `meco`/`moof`/own-`meta` keys.
