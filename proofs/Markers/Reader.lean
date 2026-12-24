import Aeneas

/-! A model of how a CommonMark reader treats backslashes: a backslash before ASCII punctuation
makes that byte literal, and any other backslash is itself literal. The model is an assumption:
it is how CommonMark and GFM define backslash escapes. -/

open Aeneas Aeneas.Std

namespace markers.proofs

/-- ASCII punctuation, the bytes a backslash escape applies to. -/
def Punct (b : U8) : Bool :=
  (decide (33 ≤ b.val) && decide (b.val ≤ 47)) || (decide (58 ≤ b.val) && decide (b.val ≤ 64)) ||
    (decide (91 ≤ b.val) && decide (b.val ≤ 96)) || (decide (123 ≤ b.val) && decide (b.val ≤ 126))

/-- The bytes a reader sees, each with whether a backslash escaped it. -/
def read : List U8 → List (U8 × Bool)
  | [] => []
  | [b] => [(b, false)]
  | b :: c :: rest =>
    if b.val = 92 ∧ Punct c = true then (c, true) :: read rest else (b, false) :: read (c :: rest)

theorem read_escape (c : U8) (rest : List U8) (hc : Punct c = true) :
    read (92#u8 :: c :: rest) = (c, true) :: read rest := by
  simp [read, hc]

theorem read_plain (b : U8) (rest : List U8)
    (h : b.val = 92 → ∀ c rest', rest = c :: rest' → Punct c = false) :
    read (b :: rest) = (b, false) :: read rest := by
  match rest with
  | [] => simp [read]
  | c :: rest' =>
    rw [read]
    split
    · rename_i hh
      simp_all [h hh.1 c rest' rfl]
    · rfl

/-- Escaping driven by a decision `E` on positions, starting at position `k`. -/
def encAux (E : Nat → Bool) : Nat → List U8 → List U8
  | _, [] => []
  | k, b :: rest => (if E k then [92#u8, b] else [b]) ++ encAux E (k + 1) rest

/-- The bytes of `l` paired with the decision `E` for their position. -/
def marks (E : Nat → Bool) : Nat → List U8 → List (U8 × Bool)
  | _, [] => []
  | k, b :: rest => (b, E k) :: marks E (k + 1) rest

theorem encAux_append (E : Nat → Bool) (k : Nat) (l : List U8) (b : U8) :
    encAux E k (l ++ [b]) = encAux E k l ++ (if E (k + l.length) then [92#u8, b] else [b]) := by
  induction l generalizing k with
  | nil => simp [encAux]
  | cons a rest ih =>
    simp only [List.cons_append, encAux, ih, List.length_cons, List.append_assoc]
    rw [show k + 1 + rest.length = k + (rest.length + 1) by omega]

theorem marks_length (E : Nat → Bool) (k : Nat) (l : List U8) : (marks E k l).length = l.length := by
  induction l generalizing k <;> simp_all [marks]

theorem marks_getElem (E : Nat → Bool) (k : Nat) (l : List U8) (j : Nat) (hj : j < l.length) :
    (marks E k l)[j]'(by rw [marks_length]; exact hj) = (l[j], E (k + j)) := by
  induction l generalizing k j with
  | nil => simp at hj
  | cons a rest ih =>
    cases j with
    | zero => simp [marks]
    | succ j =>
      simp only [marks, List.getElem_cons_succ]
      rw [ih]
      · congr 2; omega
      · simpa using hj

/-- **The reader undoes the escaping.** If every escaped byte is punctuation and every
unescaped backslash is followed by a byte that is not, the reader sees exactly the original
bytes, each flagged with the decision. -/
theorem read_encAux (E : Nat → Bool) (k : Nat) (l : List U8)
    (hp : ∀ j (h : j < l.length), E (k + j) = true → Punct l[j] = true)
    (hb : ∀ j (h : j < l.length), l[j].val = 92 → E (k + j) = false →
      ∃ h' : j + 1 < l.length, Punct l[j + 1] = false) :
    read (encAux E k l) = marks E k l := by
  induction l generalizing k with
  | nil => simp [encAux, marks, read]
  | cons b rest ih =>
    have ih' := ih (k + 1)
      (fun j h he => by
        have := hp (j + 1) (by simp; omega) (by rw [← he]; congr 1; omega)
        simpa using this)
      (fun j h h92 he => by
        obtain ⟨h1, h2⟩ := hb (j + 1) (by simp; omega) (by simpa using h92)
          (by rw [← he]; congr 1; omega)
        exact ⟨by simp at h1; omega, by simpa using h2⟩)
    by_cases hE : E k = true
    · have hb' : Punct b = true := by
        have := hp 0 (by simp) (by simpa using hE)
        simpa using this
      simp only [encAux, hE, ite_true, List.cons_append, List.nil_append, marks]
      rw [read_escape _ _ hb', ih']
    · have hE' : E k = false := by simpa using hE
      simp only [encAux, hE', Bool.false_eq_true, ite_false, List.cons_append, List.nil_append,
        marks]
      by_cases h92 : b.val = 92
      · obtain ⟨h1, h2⟩ := hb 0 (by simp) (by simpa using h92) (by simpa using hE')
        match rest, h1, h2, ih' with
        | c :: rest', _, h2, ih' =>
          have hc : Punct c = false := by simpa using h2
          have hEc : E (k + 1) = false := by
            cases h : E (k + 1) with
            | false => rfl
            | true =>
              have := hp 1 (by simp) (by simpa using h)
              simp_all
          simp only [encAux, hEc, Bool.false_eq_true, ite_false, List.cons_append,
            List.nil_append] at ih' ⊢
          rw [read_plain _ _ (fun _ c' r' he => by simp_all), ih']
      · rw [read_plain _ _ (fun h => absurd h h92), ih']

end markers.proofs
