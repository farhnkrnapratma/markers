import Markers.Funs
import Markers.Reader

open Aeneas Aeneas.Std Result

namespace markers.proofs

theorem take_succ_eq (l : List U8) (i : Nat) (h : i < l.length) :
    l.take (i + 1) = l.take i ++ [l[i]] := by
  rw [List.take_add_one, List.getElem?_eq_getElem h]
  rfl

theorem encAux_length_le (E : Nat → Bool) (k : Nat) (l : List U8) :
    (encAux E k l).length ≤ 2 * l.length := by
  induction l generalizing k with
  | nil => simp [encAux]
  | cons b rest ih => have := ih (k + 1); simp only [encAux]; split <;> simp <;> omega

theorem marks_fst (E : Nat → Bool) (k : Nat) (l : List U8) : (marks E k l).map Prod.fst = l := by
  induction l generalizing k <;> simp_all [marks]

/-- What a reader sees of `encAux E 0 l`, when the escaping meets the conditions of
`read_encAux`: exactly `l`, each byte flagged with `E` at its position. -/
theorem read_enc (E : Nat → Bool) (l : List U8)
    (hp : ∀ j (h : j < l.length), E j = true → Punct l[j] = true)
    (hb : ∀ j (h : j < l.length), l[j].val = 92 → E j = false →
      ∃ h' : j + 1 < l.length, Punct l[j + 1] = false) :
    (read (encAux E 0 l)).map Prod.fst = l ∧
      ∀ j (h : j < l.length), (read (encAux E 0 l))[j]! = (l[j], E j) := by
  rw [read_encAux E 0 l (by simpa using hp) (by simpa using hb)]
  refine ⟨marks_fst E 0 l, fun j h => ?_⟩
  rw [getElem!_pos (marks E 0 l) j (by rw [marks_length]; exact h), marks_getElem E 0 l j h]
  simp

/-- Escaping every byte of a set `P` that holds `\` and only punctuation: the reader sees exactly
the original bytes, and every byte of `P` as escaped. -/
theorem read_escaped (P : U8 → Bool) (l : List U8) (hp : ∀ b, P b = true → Punct b = true)
    (h92 : ∀ b : U8, b.val = 92 → P b = true) :
    (read (encAux (fun j => P l[j]!) 0 l)).map Prod.fst = l ∧
      ∀ j (h : j < l.length), (read (encAux (fun j => P l[j]!) 0 l))[j]! = (l[j], P l[j]) := by
  have hget : ∀ j (h : j < l.length), l[j]! = l[j] := fun j h => getElem!_pos l j h
  obtain ⟨h1, h2⟩ := read_enc (fun j => P l[j]!) l
    (fun j h he => hp _ (by rw [← hget j h]; exact he))
    (fun j h hv he => by
      have := h92 _ hv; rw [← hget j h] at this; simp_all)
  exact ⟨h1, fun j h => by rw [h2 j h, hget j h]⟩

/-! ## Link titles -/

def TitleSpecial (b : U8) : Bool := decide (b.val = 34) || decide (b.val = 92) || decide (b.val = 60)

@[step]
theorem is_title_special_spec (b : U8) :
    kernel.escape.is_title_special b ⦃ r => r = TitleSpecial b ⦄ := by
  unfold kernel.escape.is_title_special TitleSpecial
  step*

def titleE (l : List U8) (j : Nat) : Bool := TitleSpecial l[j]!

theorem link_title_loop_spec (text : Slice U8) (out : alloc.vec.Vec U8) (i : Usize)
    (hmax : 2 * text.length ≤ Usize.max) (hi : i.val ≤ text.length)
    (hout : out.val = encAux (titleE text.val) 0 (text.val.take i.val)) :
    kernel.escape.link_title_loop text out i ⦃ r =>
      r.val = encAux (titleE text.val) 0 text.val ⦄ := by
  unfold kernel.escape.link_title_loop
  apply loop.spec_decr_nat (fun p => text.length - p.2.val)
    (fun p => p.2.val ≤ text.length ∧
      p.1.val = encAux (titleE text.val) 0 (text.val.take p.2.val))
  · rintro ⟨out, i⟩ ⟨hi, hout⟩
    simp only at hi hout
    unfold kernel.escape.link_title_loop.body
    have hl := encAux_length_le (titleE text.val) 0 (text.val.take i.val)
    have hlen : out.val.length ≤ 2 * i.val := by
      rw [hout]; simp only [List.length_take] at hl; omega
    step*
    · have hk := take_succ_eq text.val i.val (by scalar_tac)
      have hE : titleE text.val i.val = TitleSpecial text.val[i.val] := by
        simp only [titleE]; rw [getElem!_pos text.val i.val (by scalar_tac)]
        exact rfl
      have htk : (List.take i.val text.val).length = i.val := by simp; scalar_tac
      split
      · step*
        · simp only [out1_post, List.length_append, List.length_singleton]; scalar_tac
        · refine ⟨by scalar_tac, ?_, by scalar_tac⟩
          simp_all
          rw [take_succ_eq _ _ (by scalar_tac), encAux_append]
          simp_all [titleE]
          exact b_post
      · step*
        refine ⟨by scalar_tac, ?_, by scalar_tac⟩
        simp_all
        rw [take_succ_eq _ _ (by scalar_tac), encAux_append]
        simp_all [titleE]
        exact b_post
    · have : i.val = text.length := by scalar_tac
      simp_all
  · exact ⟨hi, hout⟩


@[step]
theorem link_title_spec (text : Slice U8) (hmax : 2 * text.length ≤ Usize.max) :
    kernel.escape.link_title text ⦃ r => r.val = encAux (titleE text.val) 0 text.val ⦄ := by
  unfold kernel.escape.link_title
  apply link_title_loop_spec <;> simp_all [encAux]

/-- **Link titles.** A reader sees exactly the original title, with every `"`, `\` and `<`
escaped, so none of them can end the title or start markup. -/
theorem link_title_read (text : Slice U8) (hmax : 2 * text.length ≤ Usize.max) :
    kernel.escape.link_title text ⦃ r => (read r.val).map Prod.fst = text.val ∧
      ∀ j (h : j < text.length), (read r.val)[j]! = (text.val[j], TitleSpecial text.val[j]) ⦄ := by
  apply WP.spec_mono (link_title_spec text hmax)
  intro r hr
  rw [hr]
  exact read_escaped TitleSpecial text.val
    (fun b h => by simp [TitleSpecial, Punct] at *; omega)
    (fun b h => by simp [TitleSpecial, h])

/-! ## Image alt text -/

def AltSpecial (b : U8) : Bool := decide (b.val = 91) || decide (b.val = 93) || decide (b.val = 92)

@[step]
theorem is_alt_special_spec (b : U8) :
    kernel.escape.is_alt_special b ⦃ r => r = AltSpecial b ⦄ := by
  unfold kernel.escape.is_alt_special AltSpecial
  step*

def altE (l : List U8) (j : Nat) : Bool := AltSpecial l[j]!

theorem image_alt_loop_spec (text : Slice U8) (out : alloc.vec.Vec U8) (i : Usize)
    (hmax : 2 * text.length ≤ Usize.max) (hi : i.val ≤ text.length)
    (hout : out.val = encAux (altE text.val) 0 (text.val.take i.val)) :
    kernel.escape.image_alt_loop text out i ⦃ r =>
      r.val = encAux (altE text.val) 0 text.val ⦄ := by
  unfold kernel.escape.image_alt_loop
  apply loop.spec_decr_nat (fun p => text.length - p.2.val)
    (fun p => p.2.val ≤ text.length ∧
      p.1.val = encAux (altE text.val) 0 (text.val.take p.2.val))
  · rintro ⟨out, i⟩ ⟨hi, hout⟩
    simp only at hi hout
    unfold kernel.escape.image_alt_loop.body
    have hl := encAux_length_le (altE text.val) 0 (text.val.take i.val)
    have hlen : out.val.length ≤ 2 * i.val := by
      rw [hout]; simp only [List.length_take] at hl; omega
    step*
    · have hk := take_succ_eq text.val i.val (by scalar_tac)
      have hE : altE text.val i.val = AltSpecial text.val[i.val] := by
        simp only [altE]; rw [getElem!_pos text.val i.val (by scalar_tac)]
        exact rfl
      have htk : (List.take i.val text.val).length = i.val := by simp; scalar_tac
      split
      · step*
        · simp only [out1_post, List.length_append, List.length_singleton]; scalar_tac
        · refine ⟨by scalar_tac, ?_, by scalar_tac⟩
          simp_all
          rw [take_succ_eq _ _ (by scalar_tac), encAux_append]
          simp_all [altE]
          exact b_post
      · step*
        refine ⟨by scalar_tac, ?_, by scalar_tac⟩
        simp_all
        rw [take_succ_eq _ _ (by scalar_tac), encAux_append]
        simp_all [altE]
        exact b_post
    · have : i.val = text.length := by scalar_tac
      simp_all
  · exact ⟨hi, hout⟩


@[step]
theorem image_alt_spec (text : Slice U8) (hmax : 2 * text.length ≤ Usize.max) :
    kernel.escape.image_alt text ⦃ r => r.val = encAux (altE text.val) 0 text.val ⦄ := by
  unfold kernel.escape.image_alt
  apply image_alt_loop_spec <;> simp_all [encAux]

/-- **Image alt text.** A reader sees exactly the original alt text, with every `[`, `]` and `\`
escaped, so none of them can end the alt text or start a link. -/
theorem image_alt_read (text : Slice U8) (hmax : 2 * text.length ≤ Usize.max) :
    kernel.escape.image_alt text ⦃ r => (read r.val).map Prod.fst = text.val ∧
      ∀ j (h : j < text.length), (read r.val)[j]! = (text.val[j], AltSpecial text.val[j]) ⦄ := by
  apply WP.spec_mono (image_alt_spec text hmax)
  intro r hr
  rw [hr]
  exact read_escaped AltSpecial text.val
    (fun b h => by simp [AltSpecial, Punct] at *; omega)
    (fun b h => by simp [AltSpecial, h])


/-! ## Concatenating per-byte pieces -/

theorem flatMap_take_succ (f : U8 → List U8) (l : List U8) (i : Nat) (h : i < l.length) :
    (l.take (i + 1)).flatMap f = (l.take i).flatMap f ++ f l[i] := by
  rw [take_succ_eq l i h, List.flatMap_append]
  simp

theorem flatMap_length_le (f : U8 → List U8) (c : Nat) (hf : ∀ b, (f b).length ≤ c)
    (l : List U8) : (l.flatMap f).length ≤ c * l.length := by
  induction l with
  | nil => simp
  | cons b rest ih =>
    have := hf b
    simp only [List.flatMap_cons, List.length_append, List.length_cons, Nat.mul_succ]
    omega

/-! ## HTML attribute values -/

/-- The replacement of one byte: `&amp;`, `&quot;`, `&lt;`, `&gt;`, or the byte itself. -/
def entity (b : U8) : List U8 :=
  if b.val = 38 then [38#u8, 97#u8, 109#u8, 112#u8, 59#u8]
  else if b.val = 34 then [38#u8, 113#u8, 117#u8, 111#u8, 116#u8, 59#u8]
  else if b.val = 60 then [38#u8, 108#u8, 116#u8, 59#u8]
  else if b.val = 62 then [38#u8, 103#u8, 116#u8, 59#u8]
  else [b]

theorem entity_length (b : U8) : (entity b).length ≤ 6 := by
  unfold entity; split_ifs <;> simp

theorem html_attribute_loop_spec (text : Slice U8) (out : alloc.vec.Vec U8) (i : Usize)
    (hmax : 6 * text.length ≤ Usize.max) (hi : i.val ≤ text.length)
    (hout : out.val = (text.val.take i.val).flatMap entity) :
    kernel.escape.html_attribute_loop text out i ⦃ r => r.val = text.val.flatMap entity ⦄ := by
  unfold kernel.escape.html_attribute_loop
  apply loop.spec_decr_nat (fun p => text.length - p.2.val)
    (fun p => p.2.val ≤ text.length ∧ p.1.val = (text.val.take p.2.val).flatMap entity)
  · rintro ⟨out, i⟩ ⟨hi, hout⟩
    simp only at hi hout
    unfold kernel.escape.html_attribute_loop.body
    have hl := flatMap_length_le entity 6 entity_length (text.val.take i.val)
    have hlen : out.val.length ≤ 6 * i.val := by
      rw [hout]; simp only [List.length_take] at hl; omega
    step*
    · have hk := flatMap_take_succ entity text.val i.val (by scalar_tac)
      split_ifs <;> step*
      all_goals first
        | (simp_all only [List.length_append, List.length_singleton]; scalar_tac)
        | (refine ⟨by scalar_tac, ?_, by scalar_tac⟩
           simp_all only [List.append_assoc, List.cons_append, List.nil_append]
           unfold entity
           split_ifs <;> simp_all [UScalar.eq_equiv])
    · have : i.val = text.length := by scalar_tac
      simp_all
  · exact ⟨hi, hout⟩

@[step]
theorem html_attribute_spec (text : Slice U8) (hmax : 6 * text.length ≤ Usize.max) :
    kernel.escape.html_attribute text ⦃ r => r.val = text.val.flatMap entity ⦄ := by
  unfold kernel.escape.html_attribute
  apply html_attribute_loop_spec <;> simp_all

/-- **HTML attribute values.** The output is the input with each byte replaced by `entity`, and
it holds no `"`, `<` or `>`, so it can never end the attribute or open a tag. -/
theorem html_attribute_safe (text : Slice U8) (hmax : 6 * text.length ≤ Usize.max) :
    kernel.escape.html_attribute text ⦃ r => r.val = text.val.flatMap entity ∧
      ∀ c ∈ r.val, c.val ≠ 34 ∧ c.val ≠ 60 ∧ c.val ≠ 62 ⦄ := by
  apply WP.spec_mono (html_attribute_spec text hmax)
  intro r hr
  refine ⟨hr, fun c hc => ?_⟩
  rw [hr, List.mem_flatMap] at hc
  obtain ⟨b, -, hb⟩ := hc
  unfold entity at hb
  split_ifs at hb <;> simp at hb <;> rcases hb with h | h | h | h | h | h <;>
    first | (subst h; decide) | simp_all

/-! ## Link destinations -/

def UrlSpecial (b : U8) : Bool :=
  decide (b.val ≤ 32) || decide (b.val = 127) || decide (b.val = 40) || decide (b.val = 41) ||
    decide (b.val = 60) || decide (b.val = 62) || decide (b.val = 92)

@[step]
theorem is_url_special_spec (b : U8) :
    kernel.escape.is_url_special b ⦃ r => r = UrlSpecial b ⦄ := by
  unfold kernel.escape.is_url_special UrlSpecial
  step*

/-- The upper-case hex digit for `n < 16`. -/
def hexChar (n : Nat) : U8 :=
  U8.ofNat ((if n < 10 then 48 + n else 55 + n) % 256)
    (by have := Nat.mod_lt (if n < 10 then 48 + n else 55 + n) (by norm_num : 256 > 0); scalar_tac)

theorem hexChar_val (n : Nat) (h : n < 16) : (hexChar n).val = if n < 10 then 48 + n else 55 + n := by
  simp only [hexChar, U8.ofNat, UScalar.ofNat, UScalar.ofNatCore_val_eq]
  split_ifs <;> omega

theorem hexChar_safe (n : Nat) (h : n < 16) : UrlSpecial (hexChar n) = false := by
  have := hexChar_val n h
  simp only [UrlSpecial, Bool.or_eq_false_iff, decide_eq_false_iff_not]
  split_ifs at this <;> omega

@[step]
theorem hex_digit_spec (n : U8) (h : n.val < 16) :
    kernel.escape.hex_digit n ⦃ r => r = hexChar n.val ⦄ := by
  unfold kernel.escape.hex_digit
  split
  · step*
    rw [UScalar.eq_equiv, hexChar_val _ h]
    simp_all
  · step*
    rw [UScalar.eq_equiv, hexChar_val _ h]
    simp_all
    split_ifs <;> scalar_tac

/-- The replacement of one byte: `%XX` for a special byte, the byte itself otherwise. -/
def pct (b : U8) : List U8 :=
  if UrlSpecial b then [37#u8, hexChar (b.val / 16), hexChar (b.val % 16)] else [b]

theorem pct_length (b : U8) : (pct b).length ≤ 3 := by
  unfold pct; split_ifs <;> simp

theorem link_destination_loop_spec (url : Slice U8) (out : alloc.vec.Vec U8) (i : Usize)
    (hmax : 3 * url.length ≤ Usize.max) (hi : i.val ≤ url.length)
    (hout : out.val = (url.val.take i.val).flatMap pct) :
    kernel.escape.link_destination_loop url out i ⦃ r => r.val = url.val.flatMap pct ⦄ := by
  unfold kernel.escape.link_destination_loop
  apply loop.spec_decr_nat (fun p => url.length - p.2.val)
    (fun p => p.2.val ≤ url.length ∧ p.1.val = (url.val.take p.2.val).flatMap pct)
  · rintro ⟨out, i⟩ ⟨hi, hout⟩
    simp only at hi hout
    unfold kernel.escape.link_destination_loop.body
    have hl := flatMap_length_le pct 3 pct_length (url.val.take i.val)
    have hlen : out.val.length ≤ 3 * i.val := by
      rw [hout]; simp only [List.length_take] at hl; omega
    step*
    · have hk := flatMap_take_succ pct url.val i.val (by scalar_tac)
      split <;> step*
      all_goals first
        | (simp_all only [List.length_append, List.length_singleton]; scalar_tac)
        | scalar_tac
        | (refine ⟨by scalar_tac, ?_, by scalar_tac⟩
           simp_all only [List.append_assoc, List.cons_append, List.nil_append]
           unfold pct
           split_ifs <;> simp_all)
    · have : i.val = url.length := by scalar_tac
      simp_all
  · exact ⟨hi, hout⟩

@[step]
theorem link_destination_spec (url : Slice U8) (hmax : 3 * url.length ≤ Usize.max) :
    kernel.escape.link_destination url ⦃ r => r.val = url.val.flatMap pct ⦄ := by
  unfold kernel.escape.link_destination
  apply link_destination_loop_spec <;> simp_all

/-- **Link destinations.** The output is the input with each special byte percent-encoded, and
it holds no space, control character, DEL, `(`, `)`, `<`, `>` or `\`, so the destination can never
end early or break out of `(...)`. -/
theorem link_destination_safe (url : Slice U8) (hmax : 3 * url.length ≤ Usize.max) :
    kernel.escape.link_destination url ⦃ r => r.val = url.val.flatMap pct ∧
      ∀ c ∈ r.val, UrlSpecial c = false ⦄ := by
  apply WP.spec_mono (link_destination_spec url hmax)
  intro r hr
  refine ⟨hr, fun c hc => ?_⟩
  rw [hr, List.mem_flatMap] at hc
  obtain ⟨b, -, hb⟩ := hc
  unfold pct at hb
  split_ifs at hb with hs
  · simp only [List.mem_cons, List.not_mem_nil, or_false] at hb
    rcases hb with h | h | h <;> subst h
    · decide
    · exact hexChar_safe _ (by scalar_tac)
    · exact hexChar_safe _ (by omega)
  · simp at hb; subst hb; simpa using hs

/-! ## Code delimiters -/

/-- `n` bytes of `l` from position `s` on are all `b`. -/
def AllEq (l : List U8) (b : U8) (s n : Nat) : Prop := ∀ k < n, l[s + k]! = b

/-- After `i` bytes: `run` is the length of the run of `b` that ends at `i`, and `longest` is at
least as long as every run of `b` before `i`. -/
def RunInv (l : List U8) (b : U8) (longest run i : Nat) : Prop :=
  i ≤ l.length ∧ run ≤ longest ∧ longest ≤ i ∧ AllEq l b (i - run) run ∧
    (run < i → l[i - 1 - run]! ≠ b) ∧ ∀ s n, s + n ≤ i → AllEq l b s n → n ≤ longest

theorem RunInv.init (l : List U8) (b : U8) : RunInv l b 0 0 0 := by
  refine ⟨by simp, le_refl _, le_refl _, fun k hk => absurd hk (Nat.not_lt_zero k),
    fun h => absurd h (lt_irrefl 0),
    fun s n hs _ => by omega⟩

theorem RunInv.step_eq (l : List U8) (b : U8) (lo r i : Nat) (h : RunInv l b lo r i)
    (hi : i < l.length) (hb : l[i]! = b) : RunInv l b (max lo (r + 1)) (r + 1) (i + 1) := by
  obtain ⟨_, hrl, hli, hall, hmax, hwin⟩ := h
  refine ⟨by omega, by omega, by omega, fun k hk => ?_, fun hr => ?_, fun s n hs hw => ?_⟩
  · by_cases hk' : k = r
    · subst hk'; rw [show i + 1 - (k + 1) + k = i by omega]; exact hb
    · have := hall k (by omega); rwa [show i - r + k = i + 1 - (r + 1) + k by omega] at this
  · rw [show i + 1 - 1 - (r + 1) = i - 1 - r by omega]; exact hmax (by omega)
  · by_cases hsn : s + n ≤ i
    · have := hwin s n hsn hw; omega
    · by_contra hn
      have hlt : r < i := by omega
      have := hw (i - 1 - r - s) (by omega)
      rw [show s + (i - 1 - r - s) = i - 1 - r by omega] at this
      exact hmax hlt this

theorem RunInv.step_ne (l : List U8) (b : U8) (lo r i : Nat) (h : RunInv l b lo r i)
    (hi : i < l.length) (hb : l[i]! ≠ b) : RunInv l b lo 0 (i + 1) := by
  obtain ⟨_, hrl, hli, hall, hmax, hwin⟩ := h
  refine ⟨by omega, by omega, by omega, fun k hk => absurd hk (by omega), fun _ => ?_,
    fun s n hs hw => ?_⟩
  · simpa using hb
  · by_cases hsn : s + n ≤ i
    · exact hwin s n hsn hw
    · rcases Nat.eq_zero_or_pos n with hn | hn
      · omega
      have := hw (n - 1) (by omega)
      rw [show s + (n - 1) = i by omega] at this
      exact absurd this hb

theorem delimiter_len_loop_spec (code : Slice U8) (byte : U8) (longest run i : Usize)
    (hmax : code.length < Usize.max) (h : RunInv code.val byte longest.val run.val i.val) :
    kernel.escape.delimiter_len_loop code byte longest run i ⦃ r => r.val ≤ code.length ∧
      ∀ s n, s + n ≤ code.length → AllEq code.val byte s n → n ≤ r.val ⦄ := by
  unfold kernel.escape.delimiter_len_loop
  apply loop.spec_decr_nat (fun p => code.length - p.2.2.val)
    (fun p => RunInv code.val byte p.1.val p.2.1.val p.2.2.val)
  · rintro ⟨longest, run, i⟩ h
    simp only at h
    unfold kernel.escape.delimiter_len_loop.body
    have hlen := h.1
    have hrun : run.val ≤ i.val := h.2.1.trans h.2.2.1
    step*
    · have hget : code.val[i.val]! = i2 := by
        rw [i2_post]; exact getElem!_pos _ _ (by scalar_tac)
      split
      · step*
        have h' := RunInv.step_eq code.val byte _ _ _ h (by scalar_tac) (by rw [hget]; simp_all)
        split <;> step* <;> refine ⟨?_, by scalar_tac⟩ <;> rw [x_post, i3_post]
        · rwa [show max longest.val (run.val + 1) = run.val + 1 by scalar_tac] at h'
        · rwa [show max longest.val (run.val + 1) = longest.val by scalar_tac] at h'
      · step*
        have h' := RunInv.step_ne code.val byte _ _ _ h (by scalar_tac) (by rw [hget]; simp_all)
        refine ⟨?_, by scalar_tac⟩
        simp_all
    · have : i.val = code.length := by scalar_tac
      refine ⟨by have := h.2.2.1; simp_all, fun s n hs hw => ?_⟩
      exact h.2.2.2.2.2 s n (by simp_all) hw
  · exact h

/-- **Code delimiters.** The delimiter is at least `min` long and longer than every run of
`byte` in the code, so no run in the code can close it: not a code span's backticks, and not a
fence's backticks or tildes. -/
theorem delimiter_len_spec (code : Slice U8) (byte : U8) (min : Usize)
    (hmax : code.length < Usize.max) :
    kernel.escape.delimiter_len code byte min ⦃ r =>
      min.val ≤ r.val ∧ ∀ s, s + r.val ≤ code.length → ¬AllEq code.val byte s r.val ⦄ := by
  unfold kernel.escape.delimiter_len
  have hl := delimiter_len_loop_spec code byte 0#usize 0#usize 0#usize hmax (by
    simpa using RunInv.init code.val byte)
  step*

/-! ## Inline text -/

@[step]
theorem is_punct_spec (b : U8) : kernel.escape.is_punct b ⦃ r => r = Punct b ⦄ := by
  unfold kernel.escape.is_punct Punct
  step*

/-- ASCII whitespace as `char::is_whitespace` sees it. -/
def Space (b : U8) : Bool := (decide (9 ≤ b.val) && decide (b.val ≤ 13)) || decide (b.val = 32)

@[step]
theorem is_space_spec (b : U8) : kernel.escape.is_space b ⦃ r => r = Space b ⦄ := by
  unfold kernel.escape.is_space Space
  step*

/-- A byte after `<` that could make it open HTML or an autolink. -/
def Opens (n : U8) : Bool :=
  (decide (97 ≤ n.val) && decide (n.val ≤ 122)) || (decide (65 ≤ n.val) && decide (n.val ≤ 90)) ||
    decide (n.val = 47) || decide (n.val = 33) || decide (n.val = 63)

/-- The fixed rules of `must_escape` for position `i` of `l`. -/
def MustEscape (l : List U8) (i : Nat) : Bool :=
  decide (l[i]!.val = 91) || decide (l[i]!.val = 93) || decide (l[i]!.val = 96) ||
    decide (l[i]!.val = 126) ||
    (decide (l[i]!.val = 92) && (decide (l.length ≤ i + 1) || Punct l[i + 1]! || Space l[i + 1]!)) ||
    (decide (l[i]!.val = 60) && (decide (l.length ≤ i + 1) || Opens l[i + 1]!))

@[step]
theorem must_escape_spec (text : Slice U8) (i : Usize) (hi : i.val < text.length) :
    kernel.escape.must_escape text i ⦃ r => r = MustEscape text.val i.val ⦄ := by
  unfold kernel.escape.must_escape
  by_cases hn : i.val + 1 < text.length
  · have h1 := List.getElem?_eq_getElem (l := text.val) (i := i.val + 1) (by scalar_tac)
    step*
    all_goals simp only [i1_post] at *
    all_goals subst_vars
    all_goals simp_all [MustEscape, Opens, Punct, Space, UScalar.eq_equiv]
    all_goals rw [Bool.eq_iff_iff]
    all_goals simp only [Bool.or_eq_true, Bool.and_eq_true, decide_eq_true_eq]
    all_goals grind
  · have h1 := List.getElem?_eq_none (l := text.val) (i := i.val + 1) (by scalar_tac)
    step*
    all_goals simp_all [MustEscape, UScalar.eq_equiv]

/-- Whether inline text escapes position `j`: a punctuation byte the mask marks, or a fixed
rule. -/
def inlineE (l : List U8) (mask : List Bool) (j : Nat) : Bool :=
  (decide (j < mask.length) && mask[j]! && Punct l[j]!) || MustEscape l j

theorem inline_text_loop_spec (text : Slice U8) (mask : Slice Bool) (out : alloc.vec.Vec U8)
    (i : Usize) (hmax : 2 * text.length ≤ Usize.max) (hi : i.val ≤ text.length)
    (hout : out.val = encAux (inlineE text.val mask.val) 0 (text.val.take i.val)) :
    kernel.escape.inline_text_loop text mask out i ⦃ r =>
      r.val = encAux (inlineE text.val mask.val) 0 text.val ⦄ := by
  unfold kernel.escape.inline_text_loop
  apply loop.spec_decr_nat (fun p => text.length - p.2.val)
    (fun p => p.2.val ≤ text.length ∧
      p.1.val = encAux (inlineE text.val mask.val) 0 (text.val.take p.2.val))
  · rintro ⟨out, i⟩ ⟨hi, hout⟩
    simp only at hi hout
    unfold kernel.escape.inline_text_loop.body
    have hl := encAux_length_le (inlineE text.val mask.val) 0 (text.val.take i.val)
    have hlen : out.val.length ≤ 2 * i.val := by
      rw [hout]; simp only [List.length_take] at hl; omega
    step*
    · have h0 : text.val[i.val]! = text.val[i.val] := getElem!_pos text.val i.val (by scalar_tac)
      have htk : (List.take i.val text.val).length = i.val := by simp; scalar_tac
      apply WP.spec_bind (Pₘ := fun r =>
        r = (decide (i.val < mask.length) && mask.val[i.val]! && Punct text.val[i.val]!))
      · split
        · have hm : mask.val[i.val]! = mask.val[i.val] := getElem!_pos mask.val i.val (by scalar_tac)
          step*
          have hml : i.val < mask.length := by scalar_tac
          simp only [hml, decide_true, Bool.true_and, hm, h0]
          grind
        · have : ¬ i.val < mask.length := by scalar_tac
          simp [this]
      · intro marked hmarked
        split
        · step*
          all_goals first
            | (simp_all only [List.length_append, List.length_singleton]; scalar_tac)
            | (refine ⟨by scalar_tac, ?_, by scalar_tac⟩
               rw [i4_post, take_succ_eq _ _ (by scalar_tac), encAux_append, htk, Nat.zero_add]
               simp_all [inlineE]
               grind)
        · step*
          split <;> step*
          all_goals first
            | (simp_all only [List.length_append, List.length_singleton]; scalar_tac)
            | (refine ⟨by scalar_tac, ?_, by scalar_tac⟩
               rw [i4_post, take_succ_eq _ _ (by scalar_tac), encAux_append, htk, Nat.zero_add]
               simp_all [inlineE])
    · have : i.val = text.length := by scalar_tac
      simp_all
  · exact ⟨hi, hout⟩

@[step]
theorem inline_text_spec (text : Slice U8) (mask : Slice Bool) (hmax : 2 * text.length ≤ Usize.max) :
    kernel.escape.inline_text text mask ⦃ r =>
      r.val = encAux (inlineE text.val mask.val) 0 text.val ⦄ := by
  unfold kernel.escape.inline_text
  apply inline_text_loop_spec <;> simp_all [encAux]

/-- **Inline text, exact reading.** Whatever the mask says, a reader sees exactly the original
text, each byte flagged escaped exactly where `inlineE` says so: the mask can only add escapes,
and only to punctuation. -/
theorem inline_text_read (text : Slice U8) (mask : Slice Bool)
    (hmax : 2 * text.length ≤ Usize.max) :
    kernel.escape.inline_text text mask ⦃ r => (read r.val).map Prod.fst = text.val ∧
      ∀ j (h : j < text.length),
        (read r.val)[j]! = (text.val[j], inlineE text.val mask.val j) ⦄ := by
  apply WP.spec_mono (inline_text_spec text mask hmax)
  intro r hr
  rw [hr]
  apply read_enc
  · intro j h he
    have h0 : text.val[j]! = text.val[j] := getElem!_pos text.val j h
    simp only [inlineE, MustEscape, h0, Bool.or_eq_true, Bool.and_eq_true, decide_eq_true_eq]
      at he
    simp only [Punct, Bool.or_eq_true, Bool.and_eq_true, decide_eq_true_eq] at he ⊢
    omega
  · intro j h h92 he
    have h0 : text.val[j]! = text.val[j] := getElem!_pos text.val j h
    by_cases hlt : j + 1 < text.length
    · refine ⟨hlt, ?_⟩
      have h1 : text.val[j + 1]! = text.val[j + 1] := getElem!_pos text.val (j + 1) hlt
      simp_all [inlineE, MustEscape]
    · exfalso
      simp_all [inlineE, MustEscape]

/-- **Inline text, safety.** Every `[`, `]`, backtick and `~` of the text, and every `<` that
could open HTML or an autolink, reaches the reader as an escaped, literal byte: none of them can
open a link, a code span, a fence or raw HTML, whatever the mask. -/
theorem inline_text_safe (text : Slice U8) (mask : Slice Bool)
    (hmax : 2 * text.length ≤ Usize.max) :
    kernel.escape.inline_text text mask ⦃ r => (read r.val).map Prod.fst = text.val ∧
      ∀ j (h : j < text.length),
        (text.val[j].val = 91 ∨ text.val[j].val = 93 ∨ text.val[j].val = 96 ∨
          text.val[j].val = 126 ∨
          (text.val[j].val = 60 ∧ (text.length ≤ j + 1 ∨ Opens text.val[j + 1]! = true))) →
        (read r.val)[j]! = (text.val[j], true) ⦄ := by
  apply WP.spec_mono (inline_text_read text mask hmax)
  rintro r ⟨h1, h2⟩
  refine ⟨h1, fun j h hc => ?_⟩
  rw [h2 j h]
  have h0 : text.val[j]! = text.val[j] := getElem!_pos text.val j h
  simp only [Prod.mk.injEq, true_and, inlineE, MustEscape, h0]
  rcases hc with hc | hc | hc | hc | ⟨hc, ho⟩ <;> simp_all

end markers.proofs
