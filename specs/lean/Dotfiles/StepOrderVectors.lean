import Dotfiles.StepOrder

/-!
The run order of each family that `platform::step::sequence` derives, which `just gen` writes and a Rust test holds to the Rust results.
Lean checks by evaluation that each order respects every direct prerequisite, so `direct_edges_suffice` gives every transitive one.
-/

namespace Dotfiles.StepOrder.Vectors

open Dotfiles.StepOrder

/-! The steps in declaration order: 0 mise, 1 runtime, 2 github, 3 scoop, 4 winget, 5 nix, 6 desktop, 7 tools, 8 integrations, 9 python-stub, 10 keyboard, 11 sshd, 12 storage-scout, 13 fcitx5, 14 macos-defaults, 15 forge-keys, 16 claude, 17 ocaml, 18 haskell, 19 racket, 20 guard, 21 ocomment, 22 domyjob, 23 fleet, 24 retire-tmux, 25 upgrade, 26 adapters. -/

/-- Each unix step's prerequisites among the unix steps. -/
def unixAfter : Deps
  | 1 => [0]
  | 2 => [0, 1]
  | 5 => [1]
  | 6 => [5, 1]
  | 7 => [0, 5, 6, 1]
  | 8 => [7, 1]
  | 13 => [1]
  | 14 => [1]
  | 15 => [1]
  | 16 => [1]
  | 17 => [7, 1]
  | 18 => [7, 1]
  | 19 => [6, 1]
  | 20 => [1]
  | 21 => [7, 1]
  | 22 => [7, 1]
  | 23 => [7, 1]
  | 24 => [1]
  | 26 => [0, 1, 2, 5, 6, 7, 8, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24]
  | _ => []

/-- The unix launchers in run order. -/
def unixOrder : List Nat := [0, 1, 2, 5, 6, 7, 8, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 26]

theorem unix_respected : DirectlyRespected unixAfter unixOrder := by decide +kernel

theorem unix_transitive : ∀ x ∈ unixOrder, ∀ y, Reaches unixAfter x y →
    y ∈ unixOrder ∧ unixOrder.idxOf y < unixOrder.idxOf x :=
  direct_edges_suffice _ _ unix_respected

/-- Each windows step's prerequisites among the windows steps. -/
def windowsAfter : Deps
  | 1 => [0]
  | 2 => [0, 1]
  | 3 => [1]
  | 4 => [1]
  | 7 => [0, 3, 1]
  | 8 => [7, 1]
  | 9 => [1]
  | 10 => [1]
  | 11 => [1]
  | 12 => [1]
  | 16 => [1]
  | 21 => [7, 1]
  | 22 => [7, 1]
  | 26 => [0, 1, 2, 3, 4, 7, 8, 9, 10, 11, 12, 16, 21, 22]
  | _ => []

/-- The windows launchers in run order. -/
def windowsOrder : List Nat := [0, 1, 2, 3, 4, 7, 8, 9, 10, 11, 12, 16, 21, 22, 26]

theorem windows_respected : DirectlyRespected windowsAfter windowsOrder := by decide +kernel

theorem windows_transitive : ∀ x ∈ windowsOrder, ∀ y, Reaches windowsAfter x y →
    y ∈ windowsOrder ∧ windowsOrder.idxOf y < windowsOrder.idxOf x :=
  direct_edges_suffice _ _ windows_respected

end Dotfiles.StepOrder.Vectors
