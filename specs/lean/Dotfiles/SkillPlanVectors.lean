import Dotfiles.SkillPlan

/-!
The skill plans that `skill_plan_rules::plan` gives, which `just gen` writes and a Rust test holds to the Rust results.
Each theorem checks by evaluation that the Lean definition gives the same plan.
-/

namespace Dotfiles.SkillPlan.Vectors

open Dotfiles.SkillPlan

/-- The shared skills in sorted order: 0 adr, 1 android-platform-guidelines, 2 app-store-connect, 3 apple-notarization, 4 apple-platform-guidelines, 5 apple-signing, 6 approval-boundaries, 7 checked-arguments, 8 ci-budget, 9 code-signing, 10 coderabbit, 11 coderabbit-review, 12 command-line-verification, 13 concise-source, 14 decision-naming, 15 delegation, 16 development-assurance, 17 diagram-explanations, 18 domyjob, 19 doppler, 20 dotfiles, 21 editorial-assurance, 22 executable-policy, 23 exploratory-technical-writing, 24 formal-assurance, 25 functional-architecture, 26 gcp, 27 github-repository, 28 github-style-slides, 29 ideal-first-development, 30 ideal-specification, 31 japanese-lexicon, 32 just, 33 knowledge-to-skills, 34 lefthook, 35 liquid-glass-design, 36 macos-pkg, 37 macos-platform-guidelines, 38 mise, 39 monochrome-design, 40 multi-machine, 41 mutation-testing, 42 nas, 43 native-tsx-frontend, 44 ocomment, 45 orbstack, 46 oss-readme, 47 portable-skills, 48 presentation-decks, 49 pull-request, 50 registry-publishing, 51 release-evidence, 52 release-please, 53 release-workflow, 54 reliability, 55 renovate, 56 resource-coordination, 57 rust-invariants, 58 rust-release, 59 rust-tooling, 60 screenshots, 61 skill-operations, 62 soft-depth-design, 63 source-bound-interface-design, 64 sslcom-esigner, 65 storage-scout, 66 synology-dsm, 67 systematic-fixes, 68 tailscale, 69 type-contracts, 70 verification-tools, 71 xtask. -/
def catalog : Deps
  | 24 => [25]
  | 61 => [47]
  | 69 => [22]
  | 70 => [69, 22]
  | _ => []

/-- Two skills that rely on each other. -/
def cyclic : Deps
  | 0 => [1]
  | 1 => [0]
  | _ => []

/-- A skill that relies on a skill outside the catalog. -/
def unknown : Deps
  | 0 => [2]
  | _ => []

theorem plan_implementation_assurance : plan catalog 72 [16, 24, 25, 70] = .ok [16, 22, 25, 24, 69, 70] := by decide +kernel

theorem plan_skill_maintenance : plan catalog 72 [47, 61] = .ok [47, 61] := by decide +kernel

theorem plan_every_skill : plan catalog 72 [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71] = .ok [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 25, 24, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71] := by decide +kernel

theorem plan_cycle : plan cyclic 2 [0] = .error .cycle := by decide +kernel

theorem plan_unknown : plan unknown 1 [0] = .error .unknown := by decide +kernel

end Dotfiles.SkillPlan.Vectors
