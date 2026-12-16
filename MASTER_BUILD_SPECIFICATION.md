# MASTER BUILD SPECIFICATION

## Project name

- `sitinumariah-laravel-rust` (crate `sitinumariah-laravel`, lib `sitinumariah_laravel`, stem `sitinumariah`)
- Status: approved by the operator on 2026-12-16, including decisions D1 to D8 below, with no
  amendments. The build sequence in this spec follows this approval. Publishing remains gated
  on a separate operator confirmation of the exact crate and version.

## Domain and purpose

Convert signed integers and finite decimal numbers into Indonesian cardinal words (numariah):
`100` becomes `Seratus`, `-5` becomes `Minus lima`, and `1.5` becomes `Satu koma lima`.

The package owns:

- the shared three-digit grouping core, parameterized by a locale word provider, so a new
  locale adds words and spelling rules without changing the public signatures;
- Indonesian spelling rules for cardinal numbers, including the irregular forms `Sebelas`,
  `Seratus`, and `Seribu`;
- the scale words `Ribu`, `Juta`, `Miliar`, `Triliun`, `Kuadriliun`, and `Kuantiliun`;
- digit-by-digit spelling of the fractional part of a decimal number;
- the capitalization and locale options in `NumariahOptions`.

The package does not own:

- currency suffixes such as `Rupiah` (non-goal in v1, see the approval decisions);
- implementations for locales other than Indonesian in v1: v1 ships the Indonesian provider
  only, behind the locale option described in the API contract;
- ordinal numbers (`Pertama`, `Kedua`), fractions (`Setengah`), or arithmetic on numbers;
- parsing formatted text, including text with thousand separators or a decimal comma;
- persistence, models, migrations with schema, routes, views, console commands, or configuration.

## Stack

- Rust edition 2024, MSRV 1.99 (local toolchain checked 2026-12-16: `rustc 1.100.1`).
- `laravel-rust` 0.3.0, `default-features = false`, features `["database"]`. The everything
  template pins 0.1.6; the post-approval build ports the package to 0.3.0, following the sibling
  packages (for example `alpukatmentega-laravel-rust`).
- Created from the GitHub template `sarvamel/sitinumariah-laravel-rust`, then initialized with
  `scripts/init-package.sh sitinumariah-laravel sitinumariah`. The package keeps the
  `laravel-rust` dependency, `SitinumariahServiceProvider`, and `playground/` from the template.
- Database: none owned by this package. The application chooses its own driver; this package
  must not select one.
- License: MIT (template and sibling packages).

## Ecosystem search record

One capability is needed: Indonesian cardinal spelling of integers and decimals, with a
capitalization option. The search below was run on 2026-12-16 before any code was written,
following invariant 19 in `packs/laravel-rust/01-governance.md` and section 5.4 in
`packs/laravel-rust/03-architecture.md`.

| Tier | Candidate checked | Verdict | Reason |
| --- | --- | --- | --- |
| 1. Installed `laravel-rust` | Cargo registry sources and docs for installed versions 0.1.5, 0.1.6, 0.2.0, and 0.3.0 under `~/.cargo/registry/src/`; searched for `terbilang`, `number_to_words`, and `spell_number` | Framework does not provide it | No match in the installed crate sources or bundled docs. Number-to-words spelling is not a framework feature in any installed version. |
| 2. sarvamel ecosystem | `gh repo list sarvamel --limit 200` (20 repositories, names and descriptions) and local sibling checkouts under `/root/project/`; searched names and descriptions for `terbilang`, `angka`, `number`, `spell`, and `kata` | No available owner | No repository name or description matches. A text search for the same terms across sibling `*.rs`, `*.md`, and `*.toml` files (excluding this authoring repo and build output) found no matches. |
| 2. sarvamel ecosystem | `dukupalembang-laravel-rust`, the nearest candidate (integer money, tax, and rounding primitives) | Not usable as the owner; do not revise it | Its README states that it does not render locale-specific formats. Its public types are `Currency`, `Money`, `TaxRate`, and `Rounding` (`src/currency.rs`, `src/money.rs`, `src/rate.rs`); none spells numbers as words. Spelling is a separate capability under its own does-not-own statement, so the correct verdict is a new lower package, not a duplicate inside the money package. |
| Optional. General crates.io | Not relied on | Search attempted; no verdict recorded | A web search on 2026-12-16 failed with HTTP 402. Tier 3 is MAY, not MUST, under invariant 19 and does not change the verdicts above. |

Extraction test for the capability, from `03-architecture.md` section 5.4:

| Question | Answer | Reason |
| --- | --- | --- |
| Outside any entry package composition and transaction-boundary tasks? | Yes | Pure conversion. No state, no transaction, no cross-domain composition. |
| Describable in one sentence without naming a consumer? | Yes | The domain sentence at the top of this spec names no package. |
| Owns its own invariants, or is a complete pure capability with its own contract? | Yes | The irregular forms, the scale table, and the decimal digit rule are its invariants. The public API below is frozen without consumer types. |
| Public API frozen without consumer types, DTOs, or errors? | Yes | Inputs are `i64`, `f64`, and the package-owned `NumariahOptions`. The only error type is package-owned. |
| Extractable without speculative callbacks or contorted neutral parameters? | Yes | No callback, observer, or registry is needed. |
| Search confirmed no owner exists? | Yes | Tier 1 and tier 2 records above. The nearest candidate declares locale rendering out of scope. |

Conclusion: create this lower package bottom-up from the everything template. It takes the
published-crate release path, never the template-only path. Any future consumer waits for a
published version that resolves from crates.io before its domain code uses this package, per
invariant 19. No consumer is named anywhere in this package.

## Stem acceptance and decision log

| Field | Value |
| --- | --- |
| Stem | `sitinumariah` |
| Components | `siti` + `numariah` |
| Family | Light feminine given-name compound |
| Second component | Pun formation recorded by the operator: the `num-` root of `number`/`numeral` with the `-ariah` ending, following the operator examples `sitikamariah` and `sitishopiah` |
| Seam | `siti` + `numariah` reads `si-ti-nu-ma-ri-ah` with no stumble and no smoothing |
| Crate | `sitinumariah-laravel` |
| Repository | `sitinumariah-laravel-rust` |
| Self-reference | `sitinumariah` |
| Ledger status before acceptance | Absent from `packs/laravel-rust/12-project-specific/package-names.md` (checked 2026-12-16); not `active`, not `retired` |
| Accepted | 2026-12-16, by the operator, from the finalists `sitinumariah` and `sitihisabiah` |

Decisions recorded:

- The stem is a code name. It must not imply the function in the crate name, and public types
  keep functional domain names (`numariah`, `NumariahOptions`, `NumariahError`). The
  stem-derived identifier is the provider: `SitinumariahServiceProvider`.
- The `-ariah` pun formation is an operator precedent. The written family rule asks the second
  component of a given-name compound to be a name element or a foreign common word with a light
  meaning; `numariah` is neither. Acceptance is recorded here as an explicit operator decision,
  and the registry row must say so in its note instead of presenting the stem as an ordinary
  reference specimen.
- Rejected alternatives: `sitihisabiah` (`hisab` carries a religious reckoning connotation in
  Indonesian usage), `sitihitungiah` and `sitiduitiah` (operator finalists were the two above),
  `sitikazu` (clean but outside the `-iah` pattern the operator wants), and the flower, spice,
  place, and motif suggestions (`melatiputih`, `kayumanis`, `danautoba`, `megamendung`,
  `mawarmerah`). All were verified absent from the ledger, local checkouts, and the sarvamel
  GitHub org list on 2026-12-16.
- Rejected shape: a plain crate named `numariah`. That shape breaks invariant 12 (ecosystem by
  default), invariant 15 (two-word stems), and the sibling rule that a package name must not
  imply its function. It would need an explicit operator exception at initiation; the operator
  instead accepted an ecosystem stem, so no exception is requested.
- Ledger promotion is pending on purpose: after this spec is approved, add the `sitinumariah`
  row as `active` (accepted 2026-12-16) to the canonical registry in the manifesting repository
  through a pull request. Until that lands, this spec is the acceptance record.
- Spec language: English, chosen by the operator on 2026-12-16 as the default for generated
  deliverable text. Indonesian appears in this spec only as output examples.
- Multilingual readiness: the operator directed on 2026-12-16 that v1 implements Indonesian
  only, with the design ready for more locales. `NumariahOptions` therefore carries a locale
  from v1, the grouping core is locale-independent, and each locale supplies its own provider.
- Spec first: the operator chose to stop at this document before any scaffolding or code.

## Feature list v1 by module

- `src/support/` integer conversion: `numariah` and `numariah_with` for `i64` values.
- `src/support/` decimal conversion: `numariah_desimal` and `numariah_desimal_with` for finite
  `f64` values.
- `src/support/types/` value types: `NumariahOptions` with the `capitalize_first` and `locale`
  options, and the `NumariahLocale` enum.
- `src/support/locales/` locale providers: a private locale trait and the Indonesian
  implementation. The grouping core stays locale-independent; each provider supplies its words,
  its group-spelling rules, and its irregular forms.
- `src/error.rs`: `NumariahError` for inputs a decimal conversion cannot spell.
- `src/provider.rs`: `SitinumariahServiceProvider` registers an empty migration set and calls
  `discover`, following the `dukupalembang-laravel-rust` pattern for a package with no schema.
  No routes, views, assets, commands, schedule, or config section in v1.

## API contract

```rust
pub enum NumariahLocale {
    Indonesian,
}

pub struct NumariahOptions {
    pub capitalize_first: bool,
    pub locale: NumariahLocale,
}

pub enum NumariahError {
    NotFinite,
    OutOfRange,
}

pub fn numariah(value: i64) -> String;
pub fn numariah_with(value: i64, options: NumariahOptions) -> String;
pub fn numariah_desimal(value: f64) -> Result<String, NumariahError>;
pub fn numariah_desimal_with(
    value: f64,
    options: NumariahOptions,
) -> Result<String, NumariahError>;
```

`NumariahOptions::default()` must set `capitalize_first` to `true` and `locale` to
`NumariahLocale::Indonesian`. Derive the value traits (`Clone`, `Copy`, `Debug`, `PartialEq`,
`Eq`) on both types and write the `Default` impl by hand; a derived `Default` would produce
`false` for the boolean field. The convenience functions without options (`numariah`,
`numariah_desimal`) must behave exactly like the `_with` functions called with
`NumariahOptions::default()`. Locale selection is available only through the `_with`
functions.

Integer rules:

- Input range is the full `i64` range. The integer functions are infallible.
- Split the absolute value into groups of three digits. Group scales, from the lowest:
  (none), `Ribu`, `Juta`, `Miliar`, `Triliun`, `Kuadriliun`, `Kuantiliun`. The highest group
  in an `i64` is `Kuantiliun` (10^18), so no wider scale word is needed in v1.
- Irregular forms: `11` is `Sebelas`, `100` is `Seratus`, and a `Ribu` group with value `1` is
  `Seribu`. Every other group of value `1` keeps `Satu`: `1000000` is `Satu juta`, never
  `Sejuta` in v1.
- `0` is `Nol`. A negative value gets the prefix word `Minus`. Spell `i64::MIN` through its
  unsigned absolute value; never negate an `i64` to get the magnitude.
- Join words with a single space. No punctuation, no currency word, no trailing space.

Capitalization rule:

- With `capitalize_first = true` (the default), uppercase the first letter of the whole output
  and keep every other letter lowercase: `100` becomes `Seratus`, `115` becomes
  `Seratus lima belas`, `-5` becomes `Minus lima`.
- With `capitalize_first = false`, the whole output is lowercase: `100` becomes `seratus`.
- There is no all-caps mode in v1. A caller that needs capital letters applies its own casing
  to the returned string.

Locale readiness:

- The grouping core is locale-independent: it splits the absolute value into groups of three
  digits and orders the groups from the highest scale down. Sitinumariah language-specific sits
  behind a private locale provider trait in `src/support/locales/mod.rs`; the trait is not
  exported, so its internals can evolve without a public breaking change.
- A provider supplies, per locale: the zero word, the minus word, the decimal separator word,
  the word for each digit and group form, the scale word for each group index, the
  group-spelling rules, and the irregular forms. Providers return lowercase words; the
  capitalization option is applied once, after composition.
- Indonesian values in v1: zero `nol`, minus `minus`, decimal word `koma`, scales `ribu`,
  `juta`, `miliar`, `triliun`, `kuadriliun`, `kuantiliun`, and the irregulars `sebelas`,
  `seratus`, `seribu`.
- Adding a locale in a later version means one new `NumariahLocale` variant, one new provider
  implementation, and new tests. The function signatures and the `NumariahOptions` field set
  do not change. Adding an enum variant can break downstream exhaustive matches on
  `NumariahLocale`; that is acceptable while the crate version is `0.x` and must be noted in
  the changelog of the version that adds it.

Decimal rules:

- Input must be finite. `NaN` and both infinities return `NumariahError::NotFinite`.
- The integer part, in absolute value, must be below 2^63. A finite `f64` at or above that
  bound returns `NumariahError::OutOfRange`, because its integer part does not fit the `i64`
  contract.
- Fractional digits are read one by one from the shortest decimal representation of the value
  (the Rust `Display` output for `f64`), spelled after the word `koma` with no comma character
  in the output: `1.5` becomes `Satu koma lima`, `1.05` becomes `Satu koma nol lima`,
  `2.675` becomes `Dua koma enam tujuh lima`.
- An integer-valued finite `f64` has no fractional part and no `koma`: `2.0` becomes `Dua`.
- The sign applies to the whole value: `-0.5` becomes `Minus nol koma lima`, and a negative
  fractional value with integer part zero still spells `Nol` before `koma`.
- Negative zero is `Nol`. `-0.0` compares equal to `0.0`, carries no fraction, and gets no
  `Minus` prefix.
- Trailing zeros in the fraction cannot survive an `f64`: `1.50` and `1.5` are the same value
  and spell the same words. Callers that must preserve written trailing zeros need a string
  input, which is a non-goal in v1.
- There is no cap on the number of fractional digits in v1: the digit sequence of the shortest
  representation is spelled in full, including leading zeros after `koma`.

Locked examples with default options:

| Input | Output |
| --- | --- |
| `0` | `Nol` |
| `1` | `Satu` |
| `10` | `Sepuluh` |
| `11` | `Sebelas` |
| `19` | `Sembilan belas` |
| `20` | `Dua puluh` |
| `99` | `Sembilan puluh sembilan` |
| `100` | `Seratus` |
| `101` | `Seratus satu` |
| `110` | `Seratus sepuluh` |
| `115` | `Seratus lima belas` |
| `200` | `Dua ratus` |
| `999` | `Sembilan ratus sembilan puluh sembilan` |
| `1000` | `Seribu` |
| `1001` | `Seribu satu` |
| `1100` | `Seribu seratus` |
| `2000` | `Dua ribu` |
| `10000` | `Sepuluh ribu` |
| `100000` | `Seratus ribu` |
| `1000000` | `Satu juta` |
| `1500000` | `Satu juta lima ratus ribu` |
| `1000000000` | `Satu miliar` |
| `1000000000000` | `Satu triliun` |
| `1000000000000000` | `Satu kuadriliun` |
| `1000000000000000000` | `Satu kuantiliun` |
| `-5` | `Minus lima` |
| `-1000` | `Minus seribu` |
| `1.5` (decimal) | `Satu koma lima` |
| `0.5` (decimal) | `Nol koma lima` |
| `1.05` (decimal) | `Satu koma nol lima` |
| `-2.25` (decimal) | `Minus dua koma dua lima` |
| `2.0` (decimal) | `Dua` |

Boundary values for tests: `i64::MAX` (9223372036854775807) spells
`Sembilan kuantiliun dua ratus dua puluh tiga kuadriliun tiga ratus tujuh puluh dua triliun
tiga puluh enam miliar delapan ratus lima puluh empat juta tujuh ratus tujuh puluh lima ribu
delapan ratus tujuh`. `i64::MIN` is `Minus` plus the same spelling, with the final group
`delapan ratus delapan`.

## Non-goals in v1

- Currency words and formatting (`Rupiah`, `Sen`): callers append their own currency word.
- Implementations for locales other than Indonesian: v1 ships `NumariahLocale::Indonesian`
  only. The locale field and the provider boundary exist from v1, so later locales need no
  signature change.
- Ordinal spelling, fractions, percent, and Roman numerals.
- Parsing strings, decimals supplied as text, or integers wider than `i64` (`i128`, big
  integers, decimal crates). The core range decision is listed for approval below.
- Any database table, model, view, route, console command, or configuration key.

## Database design

None. The package owns no record, so there are no tables, columns, migrations with schema, or
foreign keys. `SitinumariahServiceProvider` registers an empty migration set, as
`dukupalembang-laravel-rust` does for its no-schema package. The consumer integration surface
for referenced records does not apply, because no record owned by this package is ever
referenced by another package.

## Key public types

There are no models or entities. The public contract is three items:

- `NumariahOptions` and `NumariahLocale` (value types in
  `src/support/types/numariah_options.rs` and `src/support/types/numariah_locale.rs`).
- `NumariahError` (enum in `src/error.rs`, with `thiserror` from the template dependency set).
- The four conversion functions in `src/support/`, one function per file:
  `numariah.rs`, `numariah_with.rs`, `numariah_desimal.rs`, `numariah_desimal_with.rs`.
  A private group-spelling helper shared by the integer functions gets its own file under a
  `src/support/numariah/` concern directory; it is not exported.

File placement for this package (responsibility to directory):

| Responsibility | Location |
| --- | --- |
| Module declarations and re-exports | `src/lib.rs`, `src/support/mod.rs` |
| Package wiring | `src/provider.rs` |
| Error enum | `src/error.rs` |
| Options value types | `src/support/types/numariah_options.rs`, `src/support/types/numariah_locale.rs` |
| Pure conversion functions | `src/support/<function>.rs`, private helpers in the same directory |
| Locale providers | `src/support/locales/mod.rs` (private trait), `src/support/locales/indonesian.rs` |
| Tests | unit tests beside the function files; public API tests in `tests/numariah.rs` |
| Empty migration set | `database/migrations/` (registered by the provider, no files in v1) |

No file goes to the `src/` root except `lib.rs`, `provider.rs`, and `error.rs`. No `common`,
`misc`, or catch-all helper module is created.

## Main flows

1. A caller passes an `i64` amount to `numariah` and receives the words with the first letter
   capitalized, ready to print on a document.
2. A caller that already formatted values in lowercase calls `numariah_with` with
   `capitalize_first = false`.
3. A caller with a finite measured value calls `numariah_desimal`; on `Err` it handles
   `NotFinite` or `OutOfRange` itself. This package never panics on user-supplied numbers and
   never substitutes a fallback spelling.
4. A caller selects a locale explicitly through `NumariahOptions::locale` in a `_with`
   function. In v1 the only implemented value is `NumariahLocale::Indonesian`, which is also
   the default, so explicit selection and the convenience functions agree.

## Dependencies

- `laravel-rust` 0.3.0 (`default-features = false`, features `["database"]`), ported from the
  template pin 0.1.6 during the build. The application selects the database driver.
- `thiserror` 2, already in the template dependency set, for `NumariahError`.
- No other runtime dependency. The conversion algorithm uses only `std`.
- Publishable manifests declare dependencies by crate name and version, never by `path`. Local
  playground wiring uses a path dependency or a temporary patch that is removed before commit
  and publish.

## Project-specific conventions

- Read the version-matched `laravel-rust` 0.3.0 docs before using any framework API. Do not
  infer APIs from Laravel PHP, Axum, or another Rust framework.
- Every stem-derived identifier writes the full stem as one PascalCase word:
  `SitinumariahServiceProvider`, never a clipped or per-word form. Domain types keep functional
  names and are not renamed after the stem.
- This package must not name, import, link to, or document any package above it. Only a
  consumer may name this package as its dependency.
- Never silence the compiler. No `#[allow(...)]`, no lint-level reductions, and no `-A warnings`
  flag to make a gate pass. Fix the warning or stop and report it.
- One implementation per file, per the placement table above. A file holding two public
  functions is split in the same change.
- Work happens on typed branches (`feat/`, `fix/`, `docs/`, `chore/`, `refactor/`, `test/`,
  `style/`), never directly on `main`. Commits follow Conventional Commits with a concise
  imperative summary: `docs(spec): add sitinumariah build specification`.
- Keep this spec in sync: a change to the API contract, range, scale words, or release path
  updates this file in the same change.

## Testing plan

Unit tests sit beside the function files they cover. Public API tests in `tests/numariah.rs`
exercise only the exported contract. Required cases:

- every locked example in the API contract table, as literal expected strings;
- the `i64::MIN` and `i64::MAX` boundary spellings as literals;
- `capitalize_first = false` for `100`, `-1000`, and `1.5`;
- locale equivalence: `numariah_with(v, NumariahOptions::default())` equals `numariah(v)`,
  and an explicit `NumariahLocale::Indonesian` equals the default locale, for every locked
  example;
- decimal errors: `NaN`, `f64::INFINITY`, `f64::NEG_INFINITY` return `NotFinite`; a finite
  value at or above 2^63 returns `OutOfRange`;
- decimal digit cases: `0.25` becomes `Nol koma dua lima`, `2.675` becomes
  `Dua koma enam tujuh lima`, `-0.0` becomes `Nol`, `-0.5` becomes `Minus nol koma lima`;
- irregular forms at every scale boundary: `100`, `1000`, `100000`, `1000000000`.

Gates after implementation (from the everything template matrix and the sibling gate set):

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --features sqlite
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
just test
just test-playground
just lint
just docs
just publish-dry-run
```

`just test-pg` and `just test-mysql` run when Docker services are available; they exercise the
template harness, since this package owns no schema. Template initialization itself was
verified during the build, when the init script ran on the pristine template copy (build
sequence step 3). Like the sibling packages, this initialized package removes the init script,
the `test-template` recipe, and the CI template job, because the script only accepts a
pristine template checkout. A passing dry run is a gate, not publish authorization.

## Build sequence after approval

1. Approve this spec, amending the decisions below if needed. Update this file in the same
   change as any amendment.
2. Promote the `sitinumariah` row to `active` in the canonical stem registry in the manifesting
   repository, through a pull request, with the pun note from the decision log.
3. Replace this placeholder directory with the template creation, with explicit operator
   confirmation for creating the public GitHub repository:
   `gh repo create sarvamel/sitinumariah-laravel-rust --template sarvamel/sitinumariah-laravel-rust --public --clone`.
   Copy this spec into the clone unchanged, then run
   `scripts/init-package.sh sitinumariah-laravel sitinumariah` inside the copy. Never run the
   script in the pristine template checkout.
4. Port the manifest and playground from the template pin `laravel-rust` 0.1.6 to 0.3.0, and
   remove the sample domain: greeting service and config, the `*:greet` command, routes, views,
   assets, and the example record and its migration.
5. Implement the API contract and placement table above. Set the Cargo description to:
   `Indonesian cardinal number spelling (numariah) for Laravel for Rust: signed integers and finite decimals as words.`
   Keywords: `terbilang`, `indonesian`, `numbers`, `laravel`, `rust`.
6. Run the full gate set in the testing plan. Fix causes; do not weaken checks.
7. Produce the five finishing artifacts before reporting completion: the logo set in `assets/`
   to the `manifesting-my-logo` DNA (520x200 canvas, dot at 260/47.75, foreground `#1F2A44`,
   stated dot color); the GitHub repository description set to the Cargo description and
   verified; a consumer `README.md` with logo header, owns/does-not-own scope, install and
   provider registration, minimal usage, invariants, and links to `docs/`; the `docs/` set
   (introduction, installation, usage, releasing); and a usage skill for the crate under
   `.opencode/skills/`, grounded in the shipped code.
8. Release path: published crate. Bump the version, add the `CHANGELOG.md` entry, pass
   `cargo package --list` review, and stop for explicit operator confirmation of the exact
   crate and version before any tag or publish. The template-only path is forbidden for this
   lower package.

## Constraints

- No `cargo publish`, tag, GitHub release, or `PUBLISH_CRATE=true` without explicit operator
  confirmation for the exact crate and version.
- No direct work, commit, push, or merge on `main`; changes arrive by reviewed pull request.
- No consumer name anywhere in source, docs, tests, comments, or configuration of this package.
- No database driver selection, no schema, and no cross-package foreign key, because there is
  no owned record.

## Decisions requested at the approval gate

- D1. Stem precedent: `sitinumariah` is accepted as a pun formation in the given-name family,
  with the registry note recording the `-ariah` derivation. (Already accepted by the operator
  on 2026-12-16; this gate confirms the registry wording.)
- D2. Integer core is `i64` over the full range, with the top scale word `Kuantiliun`. Wider
  integers (`i128`, big integers) are deferred to a later version.
- D3. Scale spellings in v1: `Miliar`, `Triliun`, `Kuadriliun`, `Kuantiliun`, and `Satu juta`
  and `Satu miliar` rather than `Sejuta`.
- D4. Decimal contract: finite `f64` input, shortest-representation digits spelled after
  `koma`, no cap on fractional digits, trailing zeros not preserved. A text-input decimal API
  is deferred.
- D5. `NumariahOptions` v1 has two fields: `capitalize_first` (default `true`) and `locale`
  (default `NumariahLocale::Indonesian`). No all-caps mode in v1. The locale field exists from
  v1 so later locales add a variant and a provider without changing signatures; only the
  Indonesian provider is implemented in v1.
- D6. No `Rupiah` or other currency suffix in v1.
- D7. Framework pin: port from the template `laravel-rust` 0.1.6 to 0.3.0 during the build.
- D8. The placeholder directory is replaced by the GitHub template clone in step 3 of the
  build sequence, after explicit confirmation for the public repository creation.

## Scope of this revision

The spec-first phase produced this file in a placeholder repository. The operator approved the
spec and decisions D1 to D8 on 2026-12-16, and the build sequence then ran in order: the stem
row was promoted in the manifesting registry through pull request #43, the GitHub repository
was created from the everything template and initialized, the package was ported to
`laravel-rust` 0.3.0 with the sample domain removed, the API contract was implemented and
tested, and the five finishing artifacts were produced (logo set with brand spec, GitHub
description, consumer README, `docs/` set, usage skill). The public API was renamed from
`terbilang` to `numariah` at the operator direction during the build. Step 8, publishing, has
not run: it waits for explicit operator confirmation of the exact crate and version.
