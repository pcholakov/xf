/-!
The compaction budget suffices: no level of a store grows without limit, whatever the keys are.

The first part is a model of `groups_of` and `choose` in `engine/plan.blood`, and of the limits in
`engine/config.blood`. It proves that a level above its limit gets back to it, or sheds at least
what one cycle brings. The second part follows all levels from one half of a cycle to the next, with
a growth factor that may change each time. The third follows the records of one cycle, and shows how
much compaction one of them does at most. The last part compares the model with what the code chose:

    proof/run.sh

The model leaves out keys. A table is its size and the range of the tables below that it overlaps.
Sizes are natural numbers here, and 64 bits in the code, which traps on overflow.
-/

namespace Budget

/-! ## Choosing tables -/

/-- A table of the level that sheds. It overlaps the tables `low..high` of the next level. -/
structure Table where
  bytes : Nat
  entries : Nat
  deletes : Nat
  low : Nat
  high : Nat

/-- Neighbouring tables that move together: `low..high`. -/
structure Group where
  low : Nat
  high : Nat
  bytes : Nat
  overlap : Nat
  entries : Nat
  deletes : Nat
deriving DecidableEq, Inhabited

def Group.cost (g : Group) : Nat := g.bytes + g.overlap

/-- The bytes of the tables `low..high` of the next level, whose sizes are `below`. -/
def span (below : List Nat) (low high : Nat) : Nat := ((below.drop low).take (high - low)).sum

/-- `groups_of`, from table `i` on. `g` is the group so far, and the tables below that come before
`h` are counted in it. -/
def groupsFrom (largest : Nat) (below : List Nat) : List Table → Nat → Group → Nat → List Group
  | [], _, _, _ => []
  | s :: rest, i, g, h =>
    let next : Group :=
      ⟨g.low, i + 1, g.bytes + s.bytes, g.overlap + span below (max h s.low) s.high,
        g.entries + s.entries, g.deletes + s.deletes⟩
    if largest ≤ 2 * next.bytes ∨ rest = [] then
      next :: groupsFrom largest below rest (i + 1) ⟨i + 1, i + 1, 0, 0, 0, 0⟩ 0
    else groupsFrom largest below rest (i + 1) next s.high

def groupsOf (largest : Nat) (below : List Nat) (tables : List Table) : List Group :=
  groupsFrom largest below tables 0 ⟨0, 0, 0, 0, 0, 0⟩ 0

def isBetter (isOverBytes : Bool) (g b : Group) : Bool :=
  if isOverBytes then g.overlap * b.bytes < b.overlap * g.bytes else g.overlap < b.overlap

def best (isOverBytes : Bool) : Group → List Group → Group
  | b, [] => b
  | b, g :: rest => best isOverBytes (if isBetter isOverBytes g b then g else b) rest

/-- The loop of `choose`. Returns the groups in the order in which it takes them. -/
def pick (work goal tablesMax : Nat) : Nat → List Group → Nat → Nat → Nat → List Group
  | 0, _, _, _, _ => []
  | _, [], _, _, _ => []
  | passes + 1, g :: rest, bytes, count, spent =>
    if bytes ≤ goal ∧ count ≤ tablesMax then [] else
    let b := best (goal < bytes) g rest
    if work < spent + b.cost then [] else
    b :: pick work goal tablesMax passes ((g :: rest).erase b) (bytes - b.bytes)
      (count - (b.high - b.low)) (spent + b.cost)

def tablesBytes (tables : List Table) : Nat := (tables.map (·.bytes)).sum

def bytesOf (gs : List Group) : Nat := (gs.map (·.bytes)).sum
def overlapOf (gs : List Group) : Nat := (gs.map (·.overlap)).sum
def costOf (gs : List Group) : Nat := (gs.map (·.cost)).sum

def isTombstoneHeavy (g : Group) : Bool := g.entries ≤ 2 * g.deletes

/-- Second pass of `choose`: spend remaining budget on groups with at least half deletes. -/
def pickTombstones (work : Nat) : Nat → List Group → Nat → List Group
  | 0, _, _ => []
  | passes + 1, gs, spent =>
    match gs.filter isTombstoneHeavy with
    | [] => []
    | g :: rest =>
      let b := best true g rest
      if work < spent + b.cost then [] else
      b :: pickTombstones work passes (gs.erase b) (spent + b.cost)

def choose (work goal tablesMax largest : Nat) (tables : List Table) (below : List Nat) :
    List Group :=
  let groups := groupsOf largest below tables
  let taken := pick work goal tablesMax groups.length groups (tablesBytes tables) tables.length 0
  let rest := groups.filter (fun g => !taken.contains g)
  taken ++ pickTombstones work groups.length rest (costOf taken)

/-- What `overlaps_of` returns for tables in key order: each range starts at the end of the one
before, or shares its last table. `h` is the end of the one before the first. -/
def InOrder : Nat → List Table → Prop
  | _, [] => True
  | h, s :: rest => h ≤ s.low + 1 ∧ h ≤ s.high ∧ s.low ≤ s.high ∧ InOrder s.high rest

theorem span_add (below : List Nat) {a b : Nat} (h : a ≤ b) :
    span below a b + (below.drop b).sum = (below.drop a).sum := by
  have e : below.drop b = (below.drop a).drop (b - a) := by
    rw [List.drop_drop]; congr 1; omega
  rw [span, e, ← List.sum_append, List.take_append_drop]

theorem drop_sum_le (below : List Nat) {largest : Nat} (hb : ∀ t ∈ below, t ≤ largest)
    {a h : Nat} (hh : h ≤ a + 1) : (below.drop a).sum ≤ (below.drop h).sum + largest := by
  by_cases hle : h ≤ a
  · have := span_add below hle; omega
  · have e : h = a + 1 := by omega
    subst e
    by_cases hl : a < below.length
    · rw [List.drop_eq_getElem_cons hl, List.sum_cons]
      have := hb _ (List.getElem_mem hl)
      omega
    · rw [List.drop_eq_nil_of_le (by omega)]; simp

/-- Neighbouring groups may both pay for the table that they share. Each group but the last has half
the size of the largest table, so that costs at most twice the level's own bytes. -/
theorem groupsFrom_overlap (largest : Nat) (below : List Nat) (hb : ∀ t ∈ below, t ≤ largest) :
    ∀ (tables : List Table) (i : Nat) (g : Group) (h p : Nat), InOrder p tables →
      (h = p ∨ h = 0) →
      overlapOf (groupsFrom largest below tables i g h) ≤
        g.overlap + (below.drop p).sum + (if h = p then 0 else largest)
          + 2 * (g.bytes + tablesBytes tables) := by
  intro tables
  induction tables with
  | nil => intros; simp [groupsFrom, overlapOf]
  | cons s rest ih =>
    intro i g h p ho hp
    obtain ⟨h1, h2, h3, h4⟩ := ho
    have key : span below (max h s.low) s.high + (below.drop s.high).sum ≤
        (below.drop p).sum + (if h = p then 0 else largest) := by
      have hm : max h s.low ≤ s.high := by
        rcases hp with e | e <;> omega
      rw [span_add below hm]
      split
      · rename_i e
        have := span_add below (show p ≤ max h s.low by omega); omega
      · have e : h = 0 := by rcases hp with e | e; contradiction; exact e
        subst e
        have := drop_sum_le below hb h1
        simpa using this
    have hb' : tablesBytes (s :: rest) = s.bytes + tablesBytes rest := by simp [tablesBytes]
    simp only [groupsFrom]
    split
    · rename_i hc
      have := ih (i + 1) ⟨i + 1, i + 1, 0, 0, 0, 0⟩ 0 s.high h4 (Or.inr rfl)
      simp only [overlapOf, List.map_cons, List.sum_cons] at this ⊢
      rcases hc with hc | hc
      · split at this <;> grind
      · subst hc
        simp only [groupsFrom, List.map_nil, List.sum_nil]
        omega
    · have := ih (i + 1)
        ⟨g.low, i + 1, g.bytes + s.bytes, g.overlap + span below (max h s.low) s.high,
          g.entries + s.entries, g.deletes + s.deletes⟩
        s.high s.high h4 (Or.inl rfl)
      simp only [ite_true] at this
      omega

theorem groupsFrom_bytes (largest : Nat) (below : List Nat) :
    ∀ (tables : List Table) (i : Nat) (g : Group) (h : Nat), (tables = [] → g.bytes = 0) →
      bytesOf (groupsFrom largest below tables i g h) = g.bytes + tablesBytes tables := by
  intro tables
  induction tables with
  | nil => intro i g h e; simp [groupsFrom, bytesOf, tablesBytes, e rfl]
  | cons s rest ih =>
    intro i g h _
    have hb' : tablesBytes (s :: rest) = s.bytes + tablesBytes rest := by simp [tablesBytes]
    simp only [groupsFrom]
    split
    · have := ih (i + 1) ⟨i + 1, i + 1, 0, 0, 0, 0⟩ 0 (fun _ => rfl)
      simp only [bytesOf, List.map_cons, List.sum_cons] at this ⊢
      omega
    · rename_i hc
      have := ih (i + 1)
        ⟨g.low, i + 1, g.bytes + s.bytes, g.overlap + span below (max h s.low) s.high,
          g.entries + s.entries, g.deletes + s.deletes⟩ s.high
        (fun e => absurd (Or.inr e) hc)
      grind

theorem groupsFrom_each (largest : Nat) (below : List Nat) :
    ∀ (tables : List Table) (i : Nat) (g : Group) (h : Nat),
      (∀ s ∈ tables, 0 < s.bytes ∧ s.bytes ≤ largest) → (g.bytes = 0 ∨ 2 * g.bytes < largest) →
      ∀ out ∈ groupsFrom largest below tables i g h,
        0 < out.bytes ∧ 2 * out.bytes ≤ 3 * largest := by
  intro tables
  induction tables with
  | nil => intro _ _ _ _ _ out hm; simp [groupsFrom] at hm
  | cons s rest ih =>
    intro i g h hs hg out hm
    have hs0 := hs s (by simp)
    have hr : ∀ s ∈ rest, 0 < s.bytes ∧ s.bytes ≤ largest := fun t ht => hs t (by simp [ht])
    simp only [groupsFrom] at hm
    split at hm
    · rcases List.mem_cons.mp hm with e | e
      · subst e; simp only; omega
      · exact ih _ _ _ hr (Or.inl rfl) out e
    · rename_i hc
      refine ih _ _ _ hr (Or.inr ?_) out hm
      simp only at hc ⊢
      omega

/-! ### The groups that cost least for what they move -/

theorem best_mem (over : Bool) :
    ∀ (rest : List Group) (b : Group), best over b rest ∈ b :: rest := by
  intro rest
  induction rest with
  | nil => intro b; simp [best]
  | cons g rest ih =>
    intro b
    simp only [best]
    have := ih (if isBetter over g b then g else b)
    split at this <;> simp_all <;> grind

/-- Whether `a` costs at most as much as `b` for each byte. -/
def Cheaper (a b : Group) : Prop := a.overlap * b.bytes ≤ b.overlap * a.bytes

theorem Cheaper.trans {a b c : Group} (hb : 0 < b.bytes) (h1 : Cheaper a b) (h2 : Cheaper b c) :
    Cheaper a c := by
  unfold Cheaper at *
  have e1 := Nat.mul_le_mul_right c.bytes h1
  have e2 := Nat.mul_le_mul_right a.bytes h2
  refine Nat.le_of_mul_le_mul_right (c := b.bytes) ?_ hb
  calc a.overlap * c.bytes * b.bytes = a.overlap * b.bytes * c.bytes := by ac_rfl
    _ ≤ b.overlap * a.bytes * c.bytes := e1
    _ = b.overlap * c.bytes * a.bytes := by ac_rfl
    _ ≤ c.overlap * b.bytes * a.bytes := e2
    _ = c.overlap * a.bytes * b.bytes := by ac_rfl

theorem best_cheaper : ∀ (rest : List Group) (b : Group), (∀ g ∈ b :: rest, 0 < g.bytes) →
    ∀ g ∈ b :: rest, Cheaper (best true b rest) g := by
  intro rest
  induction rest with
  | nil => intro b _ g hg; simp at hg; subst hg; simp [best, Cheaper]
  | cons a rest ih =>
    intro b hp g hg
    simp only [best]
    have ha := hp a (by simp)
    have hb := hp b (by simp)
    by_cases hc : isBetter true a b = true
    · simp only [hc, ite_true]
      have hi := ih a (fun g hg => hp g (by grind))
      simp [isBetter] at hc
      rcases List.mem_cons.mp hg with e | e
      · subst e
        exact (hi a (by simp)).trans ha (Nat.le_of_lt hc)
      · exact hi g e
    · simp only [hc]
      have hi := ih b (fun g hg => hp g (by grind))
      simp [isBetter] at hc
      rcases List.mem_cons.mp hg with e | e
      · subst e; exact hi g (by simp)
      · rcases List.mem_cons.mp e with e | e
        · subst e; exact (hi b (by simp)).trans hb hc
        · exact hi g (by simp [e])

theorem sum_erase (f : Group → Nat) {b : Group} {gs : List Group} (h : b ∈ gs) :
    (gs.map f).sum = f b + ((gs.erase b).map f).sum := by
  have := ((List.perm_cons_erase h).map f).sum_nat
  simpa using this

/-- If each step from `spent` for `moved` was no dearer than what is left, neither are all. -/
theorem cost_le_average {spent moved : Nat} : ∀ {gs : List Group},
    (∀ g ∈ gs, spent * g.bytes ≤ g.cost * moved) → spent * bytesOf gs ≤ costOf gs * moved := by
  intro gs
  induction gs with
  | nil => intro _; simp [bytesOf, costOf]
  | cons g rest ih =>
    intro h
    have h1 := h g (by simp)
    have h2 := ih (fun g hg => h g (by simp [hg]))
    simp only [bytesOf, costOf, List.map_cons, List.sum_cons, Nat.mul_add, Nat.add_mul] at *
    omega

/-- `pick` stops at its goal, or at a group that the budget has no room for. In the second case, all
groups that it took and that one cost no more for each byte than the whole level does. -/
theorem pick_spec (work goal tablesMax : Nat) :
    ∀ (passes : Nat) (gs : List Group) (count spent moved : Nat), gs.length ≤ passes →
      (∀ g ∈ gs, 0 < g.bytes) → (∀ g ∈ gs, spent * g.bytes ≤ g.cost * moved) →
      let taken := pick work goal tablesMax passes gs (bytesOf gs) count spent
      bytesOf gs ≤ goal + bytesOf taken ∨
        ∃ g ∈ gs, work < spent + costOf taken + g.cost ∧
          (spent + costOf taken + g.cost) * (moved + bytesOf gs) ≤
            (spent + costOf gs) * (moved + bytesOf taken + g.bytes) := by
  intro passes
  induction passes with
  | zero =>
    intro gs _ _ _ hl _ _
    have : gs = [] := List.length_eq_zero_iff.mp (by omega)
    subst this
    simp [bytesOf]
  | succ passes ih =>
    intro gs count spent moved hl hp hs
    cases gs with
    | nil => simp [bytesOf]
    | cons a rest =>
      simp only [pick]
      split
      · rename_i hc; left; omega
      · by_cases hover : goal < bytesOf (a :: rest)
        case neg => left; omega
        simp only [hover, decide_true]
        have hm := best_mem true rest a
        have hch := best_cheaper rest a hp
        generalize best true a rest = b at hm hch
        have hb := hp b hm
        have eb : bytesOf (a :: rest) = b.bytes + bytesOf ((a :: rest).erase b) := sum_erase _ hm
        have ec : costOf (a :: rest) = b.cost + costOf ((a :: rest).erase b) := sum_erase _ hm
        have hs' : ∀ g ∈ (a :: rest).erase b,
            (spent + b.cost) * g.bytes ≤ g.cost * (moved + b.bytes) := by
          intro g hg
          have hg' := List.mem_of_mem_erase hg
          have h1 := hs g hg'
          have h2 := hch g hg'
          unfold Cheaper at h2
          simp only [Group.cost, Nat.add_mul, Nat.mul_add] at *
          have : b.bytes * g.bytes = g.bytes * b.bytes := Nat.mul_comm _ _
          omega
        split
        · rename_i hw
          right
          refine ⟨b, hm, by simpa [costOf] using hw, ?_⟩
          have := cost_le_average hs'
          rw [eb, ec]
          simp only [costOf, bytesOf, List.map_nil, List.sum_nil, Nat.add_zero] at *
          simp only [Nat.add_mul, Nat.mul_add] at *
          omega
        · have hlen : ((a :: rest).erase b).length ≤ passes := by
            rw [List.length_erase_of_mem hm]; simp at hl ⊢; omega
          have := ih ((a :: rest).erase b) (count - (b.high - b.low)) (spent + b.cost)
            (moved + b.bytes) hlen (fun g hg => hp g (List.mem_of_mem_erase hg)) hs'
          have e : bytesOf (a :: rest) - b.bytes = bytesOf ((a :: rest).erase b) := by omega
          rw [e]
          simp only at this
          generalize pick work goal tablesMax passes ((a :: rest).erase b) _ _ _ = taken at this ⊢
          have tb : bytesOf (b :: taken) = b.bytes + bytesOf taken := by simp [bytesOf]
          have tc : costOf (b :: taken) = b.cost + costOf taken := by simp [costOf]
          rw [tb, tc]
          rcases this with h | ⟨g, hg, h1, h2⟩
          · left; omega
          · right
            refine ⟨g, List.mem_of_mem_erase hg, by omega, ?_⟩
            rw [eb, ec]
            simpa only [Nat.add_assoc] using h2

/-- What `choose` takes never costs more than the budget. -/
theorem pick_cost (work goal tablesMax : Nat) :
    ∀ (passes : Nat) (gs : List Group) (bytes count spent : Nat), spent ≤ work →
      spent + costOf (pick work goal tablesMax passes gs bytes count spent) ≤ work := by
  intro passes
  induction passes with
  | zero => intros; simpa [pick, costOf]
  | succ passes ih =>
    intro gs bytes count spent h
    cases gs with
    | nil => simpa [pick, costOf]
    | cons a rest =>
      simp only [pick]
      split
      · simpa [costOf]
      · split
        · simpa [costOf]
        · have := ih ((a :: rest).erase (best (goal < bytes) a rest))
            (bytes - (best (goal < bytes) a rest).bytes)
            (count - ((best (goal < bytes) a rest).high - (best (goal < bytes) a rest).low))
            (spent + (best (goal < bytes) a rest).cost) (by omega)
          simp only [costOf, List.map_cons, List.sum_cons] at this ⊢
          omega

/-- What `pickTombstones` adds never pushes total cost past the budget. -/
theorem pickTombstones_cost (work : Nat) :
    ∀ (passes : Nat) (gs : List Group) (spent : Nat), spent ≤ work →
      spent + costOf (pickTombstones work passes gs spent) ≤ work := by
  intro passes
  induction passes with
  | zero => intros; simpa [pickTombstones, costOf]
  | succ passes ih =>
    intro gs spent h
    simp only [pickTombstones]
    cases hf : gs.filter isTombstoneHeavy with
    | nil => simp [costOf, h]
    | cons g rest =>
      simp only
      split
      · simpa [costOf]
      · have := ih (gs.erase (best true g rest)) (spent + (best true g rest).cost) (by omega)
        simp only [costOf, List.map_cons, List.sum_cons] at this ⊢
        omega

/-- Everything `choose` takes (primary pass plus tombstone cleanup) fits within the budget. -/
theorem choose_cost (work goal tablesMax largest : Nat) (tables : List Table) (below : List Nat) :
    costOf (choose work goal tablesMax largest tables below) ≤ work := by
  simp only [choose, costOf, List.map_append, List.sum_append]
  have h1 : costOf (pick work goal tablesMax (groupsOf largest below tables).length
      (groupsOf largest below tables) (tablesBytes tables) tables.length 0) ≤ work := by
    simpa using pick_cost work goal tablesMax _ (groupsOf largest below tables)
      (tablesBytes tables) tables.length 0 (Nat.zero_le _)
  exact pickTombstones_cost work _ _ _ h1

/-- What `overlaps_of` and `merge` guarantee of a level and the next. -/
structure Fits (largest : Nat) (tables : List Table) (below : List Nat) : Prop where
  inOrder : InOrder 0 tables
  sizes : ∀ t ∈ tables, 0 < t.bytes ∧ t.bytes ≤ largest
  sizesBelow : ∀ t ∈ below, t ≤ largest

/-- A level gets down to its goal, or sheds what a cycle brings. The second holds only while the
next level is not too large: `growth + 3` times this one. -/
theorem choose_sheds {received growth goal tablesMax largest : Nat} {tables : List Table}
    {below : List Nat} (h : Fits largest tables below) :
    let moved := bytesOf
      (choose ((received + 2 * largest) * (growth + 6)) goal tablesMax largest tables below)
    tablesBytes tables ≤ goal + moved ∨
      (below.sum ≤ (growth + 3) * tablesBytes tables → received ≤ moved) := by
  have hb : bytesOf (groupsOf largest below tables) = tablesBytes tables := by
    simpa [groupsOf] using groupsFrom_bytes largest below tables 0 ⟨0, 0, 0, 0, 0, 0⟩ 0 (fun _ => rfl)
  have ho : overlapOf (groupsOf largest below tables) ≤ below.sum + 2 * tablesBytes tables := by
    simpa [groupsOf] using groupsFrom_overlap largest below h.sizesBelow tables 0 ⟨0, 0, 0, 0, 0, 0⟩
      0 0 h.inOrder (Or.inl rfl)
  have he := groupsFrom_each largest below tables 0 ⟨0, 0, 0, 0, 0, 0⟩ 0 h.sizes (Or.inl rfl)
  have hc : costOf (groupsOf largest below tables) =
      bytesOf (groupsOf largest below tables) + overlapOf (groupsOf largest below tables) := by
    generalize groupsOf largest below tables = gs
    induction gs with
    | nil => rfl
    | cons g gs ih => simp [costOf, bytesOf, overlapOf, Group.cost] at *; omega
  have := pick_spec ((received + 2 * largest) * (growth + 6)) goal tablesMax _
    (groupsOf largest below tables) tables.length 0 0 (Nat.le_refl _) (fun g hg => (he g hg).1)
    (by simp)
  simp only [hb, Nat.zero_add] at this
  simp only [choose, bytesOf, List.map_append, List.sum_append]
  generalize pick _ goal tablesMax _ _ _ _ _ = taken at this ⊢
  rcases this with h | ⟨g, hg, h1, h2⟩
  · left; simp only [bytesOf] at h; omega
  · right
    intro hy
    have hu := (he g hg).2
    have hx : 0 < tablesBytes tables := by
      have := (he g hg).1
      have := sum_erase (·.bytes) hg
      rw [← hb]; simp only [bytesOf]; omega
    have total : costOf (groupsOf largest below tables) ≤ (growth + 6) * tablesBytes tables := by
      rw [hc, hb]; simp only [Nat.add_mul] at *; omega
    have h3 := Nat.mul_lt_mul_of_pos_right h1 hx
    have h4 := Nat.le_trans h2 (Nat.mul_le_mul_right _ total)
    have h5 : (received + 2 * largest) * ((growth + 6) * tablesBytes tables) <
        (bytesOf taken + g.bytes) * ((growth + 6) * tablesBytes tables) := by
      calc _ = (received + 2 * largest) * (growth + 6) * tablesBytes tables := by ac_rfl
        _ < _ := h3
        _ ≤ _ := h4
        _ = _ := by ac_rfl
    have h6 := Nat.lt_of_mul_lt_mul_right h5
    simp only [bytesOf] at h6
    omega

/-! ## All levels over time -/

/-- The bytes in levels 1 to `level`. -/
def upTo (held : Nat → Nat) : Nat → Nat
  | 0 => 0
  | level + 1 => upTo held level + held (level + 1)

/-- One half of a cycle moves bytes down from every other level, by `moved`. Level 0 is the flush,
which only the first half has. Merging drops bytes, and never adds any. -/
structure Moves (levels parity flushed : Nat) (held after moved : Nat → Nat) : Prop where
  flush : moved 0 ≤ flushed
  others : ∀ level, 1 ≤ level → (level % 2 ≠ parity ∨ levels ≤ level) → moved level = 0
  holds : ∀ level, after (level + 1) + moved (level + 1) ≤ held (level + 1) + moved level

/-- Each level that sheds gets back to its limit, or sheds what a cycle brings, as `choose_sheds`
shows. The levels have room for what the deepest holds, as `config_grown_for` makes sure. -/
structure Sheds (levels parity received growth : Nat) (limit held moved : Nat → Nat) : Prop where
  sheds : ∀ level, 1 ≤ level → level < levels → level % 2 = parity →
    held level ≤ limit level + moved level ∨
      (held (level + 1) ≤ (growth + 3) * held level → received ≤ moved level)
  deepest : ∀ level, level + 1 = levels → held levels ≤ growth * limit level

/-- What levels 1 to `level` may hold together at the end of a cycle. -/
def bound (received : Nat) (limit : Nat → Nat) (level : Nat) : Nat :=
  upTo limit level + level / 2 * received

/-- `cap` is at least every limit, and grows by no more than the budget can follow. -/
structure Caps (levels received growth : Nat) (limit cap : Nat → Nat) : Prop where
  limits : ∀ level, 1 ≤ level → level < levels → limit level ≤ cap level
  steps : ∀ level, 1 ≤ level → level + 1 < levels →
    bound received cap (level + 1) ≤ (growth + 4) * cap level

theorem upTo_after {levels parity flushed : Nat} {held after moved : Nat → Nat}
    (h : Moves levels parity flushed held after moved) :
    ∀ level, upTo after level + moved level ≤ upTo held level + moved 0 := by
  intro level
  induction level with
  | zero => simp [upTo]
  | succ level ih => have := h.holds level; simp only [upTo]; omega

theorem upTo_mono {a b : Nat → Nat} {levels : Nat}
    (h : ∀ level, 1 ≤ level → level < levels → a level ≤ b level) :
    ∀ level, level < levels → upTo a level ≤ upTo b level := by
  intro level
  induction level with
  | zero => intro _; simp [upTo]
  | succ level ih =>
    intro hl
    have := ih (by omega); have := h (level + 1) (by omega) hl
    simp only [upTo]; omega

/-- If a level is above its cap, the budget suffices for it. -/
theorem sheds_enough {levels parity received growth : Nat} {limit cap held moved : Nat → Nat}
    (hs : Sheds levels parity received growth limit held moved)
    (hc : Caps levels received growth limit cap) {level : Nat} (h1 : 1 ≤ level)
    (h2 : level < levels) (h3 : level % 2 = parity)
    (hb : level + 1 < levels → upTo held (level + 1) ≤ bound received cap (level + 1)) :
    held level ≤ cap level + moved level ∨ received ≤ moved level := by
  have hl := hc.limits level h1 h2
  rcases hs.sheds level h1 h2 h3 with h | h
  · left; omega
  · by_cases hx : held level ≤ cap level
    · left; omega
    · right
      apply h
      by_cases hd : level + 1 < levels
      · have s1 := hb hd
        have s2 := hc.steps level h1 hd
        have s3 : (growth + 4) * cap level ≤ (growth + 4) * held level :=
          Nat.mul_le_mul_left _ (by omega)
        have s4 : held level ≤ upTo held level := by
          cases level with
          | zero => omega
          | succ n => simp only [upTo]; omega
        simp only [upTo, Nat.add_mul] at *
        omega
      · have e : level + 1 = levels := by omega
        have s1 := hs.deepest level e
        have s2 : growth * limit level ≤ growth * held level := Nat.mul_le_mul_left _ (by omega)
        rw [e, Nat.add_mul]
        omega

/-- What holds in the middle of a cycle. Odd levels have yet to shed. -/
def boundMiddle (received : Nat) (cap : Nat → Nat) (level : Nat) : Nat :=
  bound received cap level + level % 2 * received

theorem first_half {levels received growth : Nat} {limit cap held after moved : Nat → Nat}
    (hm : Moves levels 0 received held after moved)
    (hs : Sheds levels 0 received growth limit held moved)
    (hc : Caps levels received growth limit cap)
    (hb : ∀ level, level < levels → upTo held level ≤ bound received cap level) :
    ∀ level, level < levels → upTo after level ≤ boundMiddle received cap level := by
  intro level hl
  have hf := hm.flush
  have ha := upTo_after hm level
  have hb0 := hb level hl
  rcases Nat.mod_two_eq_zero_or_one level with e | e
  · cases level with
    | zero => simp [upTo]
    | succ n =>
      simp only [boundMiddle, e, Nat.zero_mul, Nat.add_zero]
      rcases sheds_enough hs hc (by omega) hl e (hb _) with h | h
      · have h4 := upTo_after hm n
        have h5 := hb n (by omega)
        have h6 := hm.holds n
        have h7 := hm.others n
        have h8 : moved n = 0 := h7 (by omega) (Or.inl (by omega))
        have h9 : (n + 1) / 2 = n / 2 + 1 := by omega
        simp only [bound, upTo, h9, Nat.add_mul] at *
        omega
      · omega
  · simp only [boundMiddle, e, Nat.one_mul]
    omega

theorem second_half {levels received growth : Nat} {limit cap held after moved : Nat → Nat}
    (hm : Moves levels 1 0 held after moved)
    (hs : Sheds levels 1 received growth limit held moved)
    (hc : Caps levels received growth limit cap)
    (hb : ∀ level, level < levels → upTo held level ≤ boundMiddle received cap level) :
    ∀ level, level < levels → upTo after level ≤ bound received cap level := by
  intro level hl
  have hf := hm.flush
  have ha := upTo_after hm level
  have hb0 := hb level hl
  rcases Nat.mod_two_eq_zero_or_one level with e | e
  · simp only [boundMiddle, e] at hb0
    omega
  · cases level with
    | zero => simp at e
    | succ n =>
      simp only [boundMiddle, e, Nat.one_mul] at hb0
      have hb2 : n + 1 + 1 < levels →
          upTo held (n + 1 + 1) ≤ bound received cap (n + 1 + 1) := by
        intro h
        have := hb _ h
        have e2 : (n + 1 + 1) % 2 = 0 := by omega
        simpa [boundMiddle, e2] using this
      rcases sheds_enough hs hc (by omega) hl e hb2 with h | h
      · have h4 := upTo_after hm n
        have h5 := hb n (by omega)
        have h6 := hm.holds n
        have h8 : moved n = 0 := by
          by_cases h0 : n = 0
          · subst h0; omega
          · exact hm.others n (by omega) (Or.inl (by omega))
        have h9 : (n + 1) / 2 = n / 2 := by omega
        have h10 : n % 2 = 0 := by omega
        simp only [boundMiddle, bound, upTo, h9, h10] at *
        omega
      · omega

theorem bound_mono {levels received : Nat} {a b : Nat → Nat}
    (h : ∀ level, 1 ≤ level → level < levels → a level ≤ b level) {level : Nat}
    (hl : level < levels) : bound received a level ≤ bound received b level := by
  have := upTo_mono h level hl
  simp only [bound]; omega

/-- A store from its creation on. `held k` is what each level has before half `k`. A cycle is an
even half and the odd one after it. The growth factor may be another one in each half. -/
structure Run (levels received : Nat) (growth : Nat → Nat) (limit held : Nat → Nat → Nat) :
    Prop where
  starts : ∀ level, held 0 level = 0
  first : ∀ k, k % 2 = 0 → ∃ moved, Moves levels 0 received (held k) (held (k + 1)) moved ∧
    Sheds levels 0 received (growth k) (limit k) (held k) moved
  second : ∀ k, k % 2 = 1 → ∃ moved, Moves levels 1 0 (held k) (held (k + 1)) moved ∧
    Sheds levels 1 received (growth k) (limit k) (held k) moved

theorem stays_bounded {levels received : Nat} {growth : Nat → Nat}
    {limit held cap : Nat → Nat → Nat} (h : Run levels received growth limit held)
    (hc : ∀ k, Caps levels received (growth k) (limit k) (cap k))
    (hg : ∀ k level, 1 ≤ level → level < levels → cap k level ≤ cap (k + 1) level) :
    ∀ k level, level < levels → upTo (held k) level ≤
      if k % 2 = 0 then bound received (cap k) level else boundMiddle received (cap k) level := by
  intro k
  induction k with
  | zero =>
    intro level _
    have : upTo (held 0) level = 0 := by
      induction level with
      | zero => rfl
      | succ n ih => simp [upTo, h.starts, ih (by omega)]
    omega
  | succ k ih =>
    intro level hl
    have hm := bound_mono (received := received) (hg k) hl
    rcases Nat.mod_two_eq_zero_or_one k with e | e
    · obtain ⟨moved, m, s⟩ := h.first k e
      have := first_half m s (hc k) (by simpa [e] using ih) level hl
      have e2 : (k + 1) % 2 = 1 := by omega
      simp only [e2, boundMiddle] at *
      simp; omega
    · obtain ⟨moved, m, s⟩ := h.second k e
      have := second_half m s (hc k) (by simpa [e] using ih) level hl
      have e2 : (k + 1) % 2 = 0 := by omega
      simp only [e2, ite_true]; omega

/-! ## Configurations -/

/-- The fields of `Config` that matter here. -/
structure Config where
  memtable : Nat
  record : Nat
  table : Nat
  level1 : Nat
  growth : Nat
  levels : Nat

/-- What `Config.validate` accepts. It checks more, which the proof does not need. -/
structure Config.Valid (c : Config) : Prop where
  record : c.record ≤ c.memtable
  memtable : c.memtable ≤ c.level1
  growth : 2 ≤ c.growth
  levels : 2 ≤ c.levels

def Config.largest (c : Config) : Nat := c.table + c.table / 2 + c.record
/-- The most bytes of a flush. The last record can go over the limit of the memtable. -/
def Config.received (c : Config) : Nat := c.memtable + c.record
def Config.shed (c : Config) : Nat := c.received + 2 * c.largest
def Config.work (c : Config) (growth : Nat) : Nat := c.shed * (growth + 6)
def Config.limit (c : Config) (growth level : Nat) : Nat := c.level1 * growth ^ (level - 1)
def Config.tablesMax (c : Config) (growth level : Nat) : Nat :=
  (2 * c.limit growth level + c.table - 1) / c.table

theorem lt_two_pow (n : Nat) : n + 1 ≤ 2 ^ n := by
  induction n with
  | zero => simp
  | succ n ih => rw [Nat.pow_succ]; omega

theorem Config.limit_succ (c : Config) (growth n : Nat) :
    c.limit growth (n + 2) = growth * c.limit growth (n + 1) := by
  simp only [Config.limit, Nat.add_sub_cancel, show n + 2 - 1 = n + 1 from rfl, Nat.pow_succ]
  ac_rfl

/-- The levels above one hold less than it does. -/
theorem Config.limits_above (c : Config) {growth : Nat} (h : 2 ≤ growth) (n : Nat) :
    upTo (c.limit growth) n + c.level1 ≤ c.limit growth (n + 1) := by
  induction n with
  | zero => simp [upTo, Config.limit]
  | succ n ih =>
    have := c.limit_succ growth n
    have : 2 * c.limit growth (n + 1) ≤ growth * c.limit growth (n + 1) := Nat.mul_le_mul_right _ h
    simp only [upTo, Nat.add_assoc, Nat.reduceAdd] at *; omega

theorem Config.limit_two_pow (c : Config) {growth : Nat} (h : 2 ≤ growth) (n : Nat) :
    c.level1 * 2 ^ n ≤ c.limit growth (n + 1) :=
  Nat.mul_le_mul_left _ (Nat.pow_le_pow_left h n)

/-- The constant in `level_work_max` suffices for levels at their limits. -/
theorem Config.caps_steps (c : Config) (hv : c.Valid) {growth : Nat} (h : 2 ≤ growth) (n : Nat) :
    bound c.received (c.limit growth) (n + 2) ≤ (growth + 4) * c.limit growth (n + 1) := by
  have h1 := c.limits_above h n
  have h2 := c.limit_succ growth n
  have h3 := c.limit_two_pow h n
  have h4 := hv.record
  have h5 := hv.memtable
  have h6 : (n + 2) / 2 * c.received ≤ (n + 2) / 2 * (2 * c.level1) :=
    Nat.mul_le_mul_left _ (by simp only [Config.received]; omega)
  have h7 : (n + 2) / 2 * 2 * c.level1 ≤ (n + 2) * c.level1 :=
    Nat.mul_le_mul_right _ (by omega)
  have h8 : (n + 1) * c.level1 ≤ 2 ^ n * c.level1 := Nat.mul_le_mul_right _ (lt_two_pow n)
  have h9 : c.level1 * 2 ^ n = 2 ^ n * c.level1 := Nat.mul_comm _ _
  have h10 : (n + 2) / 2 * (2 * c.level1) = (n + 2) / 2 * 2 * c.level1 := by ac_rfl
  have h11 : (n + 2) * c.level1 = (n + 1) * c.level1 + c.level1 := by
    rw [← Nat.succ_mul]
  simp only [bound, upTo, Nat.add_mul, Nat.add_assoc, Nat.reduceAdd] at *
  omega

/-- **While a store does not shrink,** the caps are the limits themselves. So levels 1 to `level`
never hold more than their limits together, and one flush for each two levels. -/
theorem bounded_while_growing (c : Config) (hv : c.Valid) {growth : Nat → Nat}
    {held : Nat → Nat → Nat} (hg : ∀ k, c.growth ≤ growth k ∧ growth k ≤ growth (k + 1))
    (h : Run c.levels c.received growth (fun k => c.limit (growth k)) held) :
    ∀ k level, level < c.levels →
      upTo (held (2 * k)) level ≤ bound c.received (c.limit (growth (2 * k))) level := by
  intro k level hl
  have g2 : ∀ k, 2 ≤ growth k := fun k => Nat.le_trans hv.growth (hg k).1
  have := stays_bounded (cap := fun k => c.limit (growth k)) h
    (fun k => ⟨fun _ _ _ => Nat.le_refl _, fun level h1 _ => by
      obtain ⟨n, rfl⟩ : ∃ n, level = n + 1 := ⟨level - 1, by omega⟩
      exact c.caps_steps hv (g2 k) n⟩)
    (fun k level _ _ => Nat.mul_le_mul_left _ (Nat.pow_le_pow_left (hg k).2 _))
    (2 * k) level hl
  simpa using this

/-- **Whatever a store does,** also if it grows far beyond its planned size and shrinks again, its
levels stay below a bound that the largest growth factor so far gives. It is `limit` for level 1 as
large as the largest limit was, and a growth factor of 2. -/
theorem bounded_always (c : Config) (hv : c.Valid) {growth : Nat → Nat} {largest : Nat}
    {held : Nat → Nat → Nat} (hg : ∀ k, c.growth ≤ growth k ∧ growth k ≤ largest)
    (h : Run c.levels c.received growth (fun k => c.limit (growth k)) held) :
    ∀ k level, level < c.levels →
      upTo (held (2 * k)) level ≤
        bound c.received ({ c with level1 := c.limit largest c.levels }.limit 2) level := by
  intro k level hl
  have g2 : ∀ k, 2 ≤ growth k := fun k => Nat.le_trans hv.growth (hg k).1
  have gl : 1 ≤ largest := Nat.le_trans (by have := g2 0; omega) (hg 0).2
  have h1 : c.level1 ≤ c.limit largest c.levels :=
    Nat.le_mul_of_pos_right _ (Nat.pow_pos gl)
  let wide : Config := { c with level1 := c.limit largest c.levels }
  have hw : wide.Valid := ⟨hv.record, Nat.le_trans hv.memtable h1, hv.growth, hv.levels⟩
  have := stays_bounded (cap := fun _ => wide.limit 2) h
    (fun k => ⟨fun level h2 h3 => by
      refine Nat.le_trans ?_ (Nat.le_mul_of_pos_right _ (Nat.pow_pos (by omega)))
      refine Nat.mul_le_mul_left _ ?_
      exact Nat.le_trans (Nat.pow_le_pow_left (hg k).2 _) (Nat.pow_le_pow_right gl (by omega)),
      fun level h2 _ => by
      obtain ⟨n, rfl⟩ : ∃ n, level = n + 1 := ⟨level - 1, by omega⟩
      refine Nat.le_trans (wide.caps_steps hw (Nat.le_refl 2) n) (Nat.mul_le_mul_right _ ?_)
      have := g2 k; omega⟩)
    (fun _ _ _ _ => Nat.le_refl _) (2 * k) level hl
  simpa using this

/-- The link between the two parts: a store whose levels shed what `choose` takes is a `Run`, as
long as its tables are no larger than `Config.table_bytes_max` and its goals are within the limits. -/
theorem sheds_of_choose (c : Config) {parity growth : Nat} {held moved : Nat → Nat}
    (hd : held c.levels ≤ c.limit growth c.levels) (hl : 2 ≤ c.levels)
    (h : ∀ level, 1 ≤ level → level < c.levels → level % 2 = parity →
      ∃ tables below goal, Fits c.largest tables below ∧ held level = tablesBytes tables ∧
        held (level + 1) = below.sum ∧ goal ≤ c.limit growth level ∧
        moved level = bytesOf (choose (c.work growth) goal (c.tablesMax growth level) c.largest
          tables below)) :
    Sheds c.levels parity c.received growth (c.limit growth) held moved := by
  constructor
  · intro level h1 h2 h3
    obtain ⟨tables, below, goal, hf, e1, e2, e3, e4⟩ := h level h1 h2 h3
    have := choose_sheds (received := c.received) (growth := growth) (goal := goal)
      (tablesMax := c.tablesMax growth level) hf
    simp only [Config.work, Config.shed] at e4
    rw [e1, e2, e4]
    rcases this with h | h
    · left; omega
    · exact Or.inr h
  · intro level e
    obtain ⟨n, rfl⟩ : ∃ n, level = n + 1 := ⟨level - 1, by omega⟩
    rw [← c.limit_succ growth n, show n + 2 = c.levels from e]
    exact hd

/-! ## The work of one record -/

/-- `work_due`: how much of a half that reads `work` is due when the cycle is at `progress`. The half
falls due from `start` on, over `steps`. -/
def dueOf (start steps work progress : Nat) : Nat :=
  (work * min (progress - start) steps + steps - 1) / steps

/-- `job_advance`, from `done` to `after`. It merges whole entries, so it can go beyond `wanted`, but
by less than the two of `entries` bytes that it takes last. -/
structure Advance (work entries wanted done after : Nat) : Prop where
  within : after ≤ work
  onward : done ≤ after
  reaches : min wanted work ≤ after
  stops : wanted ≤ done → after = done
  over : after ≤ max done (wanted + entries)

/-- The compaction of a cycle: what each half reads, and the steps of progress that it falls due
over. The first one's begin at `flush`, and the second one's where those end. -/
structure Halves where
  flush : Nat
  steps1 : Nat
  steps2 : Nat
  work1 : Nat
  work2 : Nat

def Halves.half (h : Halves) : Nat := h.flush + h.steps1
def Halves.due1 (h : Halves) (progress : Nat) : Nat := dueOf h.flush h.steps1 h.work1 progress
def Halves.due2 (h : Halves) (progress : Nat) : Nat := dueOf h.half h.steps2 h.work2 progress

/-- One record's share: `Store.work_for`, or `Store.end_cycle` when `to` is the end of the cycle. It
takes the halves from `x1` and `x2` bytes done to `y1` and `y2`. It may do `ahead` bytes before they
are due, as far as what is due at some later progress, which is `lead1` and `lead2` here. -/
structure Share (h : Halves) (entries ahead to x1 x2 y1 y2 : Nat) : Prop where
  first : ∃ lead1, Advance h.work1 entries
    (max (h.due1 to) (min lead1 (x1 + ahead))) x1 y1
  second : ∃ lead2, y1 = h.work1 → Advance h.work2 entries
    (max (h.due2 to) (min lead2 (x2 + (ahead - (y1 - x1))))) x2 y2
  /-- The second half is planned on what the first one wrote. -/
  waits : y1 ≠ h.work1 → y2 = x2

/-- What can be done after a record that takes the cycle to `progress`. A loan is back before the
store needs it, and then all of it is done, so it only adds to this. -/
inductive Done (h : Halves) (entries ahead : Nat) : Nat → Nat → Nat → Prop where
  | starts {progress} : progress ≤ h.flush → Done h entries ahead progress 0 0
  | record {progress to x1 x2 y1 y2} : Done h entries ahead progress x1 x2 → progress ≤ to →
      Share h entries ahead to x1 x2 y1 y2 → Done h entries ahead to y1 y2
  | early {progress x1 x2 y1 y2} : Done h entries ahead progress x1 x2 → x1 ≤ y1 → x2 ≤ y2 →
      Done h entries ahead progress y1 y2

theorem due_before {start steps work progress : Nat} (hs : 0 < steps) (h : progress ≤ start) :
    dueOf start steps work progress = 0 := by
  simp only [dueOf, show progress - start = 0 by omega, Nat.zero_min, Nat.mul_zero, Nat.zero_add]
  exact Nat.div_eq_of_lt (by omega)

theorem due_after {start steps work progress : Nat} (hs : 0 < steps) (h : start + steps ≤ progress) :
    dueOf start steps work progress = work := by
  simp only [dueOf, show min (progress - start) steps = steps by omega]
  rw [Nat.add_sub_assoc (by omega), Nat.mul_comm, Nat.mul_add_div hs, Nat.div_eq_of_lt (by omega)]
  rfl

/-- What falls due in a half between two records is in proportion to the progress between them. -/
theorem due_grows {start steps work rate p q : Nat} (hs : 0 < steps) (hr : work ≤ rate * steps) :
    dueOf start steps work q ≤ dueOf start steps work p +
      rate * (min (q - start) steps - min (p - start) steps) := by
  simp only [dueOf]
  generalize min (q - start) steps = b
  generalize min (p - start) steps = a
  rw [← Nat.add_mul_div_left _ _ hs]
  apply Nat.div_le_div_right
  have h1 : work * b ≤ work * a + work * (b - a) := by
    rw [← Nat.mul_add]; exact Nat.mul_le_mul_left _ (by omega)
  have h2 : work * (b - a) ≤ steps * (rate * (b - a)) := by
    calc _ ≤ rate * steps * (b - a) := Nat.mul_le_mul_right _ hr
      _ = _ := by ac_rfl
  omega

/-- Work never falls behind the records. -/
theorem Done.keeps_up {h : Halves} {entries ahead progress x1 x2 : Nat} (h1 : 0 < h.steps1)
    (h2 : 0 < h.steps2) (hd : Done h entries ahead progress x1 x2) :
    h.due1 progress ≤ x1 ∧ h.due2 progress ≤ x2 := by
  have cap : ∀ {start steps work p}, 0 < steps → dueOf start steps work p ≤ work := by
    intro start steps work p hs
    have := due_grows (start := start) (p := start) (q := p) (rate := work) hs
      (Nat.le_mul_of_pos_right work hs)
    simp only [dueOf]
    refine Nat.le_of_lt_succ ((Nat.div_lt_iff_lt_mul hs).mpr ?_)
    have : work * min (p - start) steps ≤ work * steps := Nat.mul_le_mul_left _ (by omega)
    rw [Nat.succ_mul]; omega
  induction hd with
  | starts hp =>
    exact ⟨by rw [Halves.due1, due_before h1 hp]; omega,
      by rw [Halves.due2, due_before h2 (by simp only [Halves.half]; omega)]; omega⟩
  | early _ e1 e2 ih => omega
  | @record progress to x1 x2 y1 y2 _ _ s ih =>
    obtain ⟨⟨lead1, a1⟩, ⟨lead2, a2⟩, wait⟩ := s
    have c1 : h.due1 to ≤ h.work1 := cap h1
    have c2 : h.due2 to ≤ h.work2 := cap h2
    have r1 := a1.reaches
    refine ⟨by omega, ?_⟩
    by_cases e : y1 = h.work1
    · have := (a2 e).reaches; omega
    · have : to < h.half := by
        apply Decidable.byContradiction
        intro hc
        have : h.due1 to = h.work1 := due_after h1 (by simp only [Halves.half] at hc; omega)
        have := a1.within
        omega
      rw [Halves.due2, due_before h2 (by omega)]; omega

/-- **One record reads no more than what falls due with it,** or than it may do ahead if that is
more, and the entries that it takes last. `rate` is for each step of progress. -/
theorem record_bounded {h : Halves} {entries ahead rate progress to x1 x2 y1 y2 : Nat}
    (h1 : 0 < h.steps1) (h2 : 0 < h.steps2) (r1 : h.work1 ≤ rate * h.steps1)
    (r2 : h.work2 ≤ rate * h.steps2) (hd : Done h entries ahead progress x1 x2)
    (hp : progress ≤ to) (s : Share h entries ahead to x1 x2 y1 y2) :
    (y1 - x1) + (y2 - x2) ≤ max (rate * (to - progress)) ahead + entries := by
  obtain ⟨k1, k2⟩ := hd.keeps_up h1 h2
  have g1 : h.due1 to ≤ h.due1 progress + _ := due_grows (p := progress) h1 r1
  have g2 : h.due2 to ≤ h.due2 progress + _ := due_grows (p := progress) h2 r2
  have g3 : rate * (min (to - h.flush) h.steps1 - min (progress - h.flush) h.steps1) +
      rate * (min (to - h.half) h.steps2 - min (progress - h.half) h.steps2) ≤
        rate * (to - progress) := by
    rw [← Nat.mul_add]
    exact Nat.mul_le_mul_left _ (by simp only [Halves.half]; omega)
  obtain ⟨⟨lead1, a1⟩, ⟨lead2, a2⟩, wait⟩ := s
  have o1 := a1.over
  have s1 := a1.stops
  have n1 := a1.onward
  by_cases e : y1 = h.work1
  · have o2 := (a2 e).over
    have s2 := (a2 e).stops
    have n2 := (a2 e).onward
    have w1 := a1.within
    by_cases hc : h.half ≤ to
    · have d1 : h.due1 to = h.work1 := due_after h1 (by simpa only [Halves.half] using hc)
      omega
    · have d2 : h.due2 to = 0 := due_before h2 (by omega)
      omega
  · have := wait e
    omega

def Config.flushWork (c : Config) : Nat := c.received + c.level1
def Config.cycleWork (c : Config) (growth : Nat) : Nat :=
  c.flushWork + (c.levels - 1) * c.work growth

/-- `record_work_max`, for a record that takes the cycle `steps` further. -/
def Config.recordWork (c : Config) (growth steps : Nat) : Nat :=
  max ((c.cycleWork growth / 28672 + 1) * steps) (c.table / 8) + 2 * c.record

/-- **No record reads more than `record_work_max`.** The numbers are `PROGRESS_FLUSH`, and what is
left from there to `PROGRESS_HALF` and from there to `PROGRESS_FULL`. `Store` asserts that each half
reads no more than the cycle may, which `pick_cost` shows of each level. -/
theorem record_within (c : Config) {growth work1 work2 progress to x1 x2 y1 y2 : Nat}
    (h1 : work1 ≤ c.cycleWork growth) (h2 : work2 ≤ c.cycleWork growth)
    (hd : Done ⟨4096, 28672, 32768, work1, work2⟩ (2 * c.record) (c.table / 8) progress x1 x2)
    (hp : progress ≤ to)
    (s : Share ⟨4096, 28672, 32768, work1, work2⟩ (2 * c.record) (c.table / 8) to x1 x2 y1 y2) :
    (y1 - x1) + (y2 - x2) ≤ c.recordWork growth (to - progress) := by
  refine record_bounded (by simp) (by simp) ?_ ?_ hd hp s <;> simp only <;> omega

/-! ## Goals, and growth factors -/

/-- `level_bytes_goal`. `held` has the bytes of each level, from level 1 on. -/
def goalOf (c : Config) (growth level : Nat) (held : List Nat) : Nat :=
  let limit := c.limit growth level
  let deeper := (held.drop level).reverse.dropWhile (· == 0)
  match deeper with
  | [] => limit
  | _ =>
    let share := deeper.foldl (fun share bytes => max share bytes / growth) 0
    let bytes := held.getD (level - 1) 0
    min limit (max (max share c.level1) (bytes - c.shed))

theorem goal_le_limit (c : Config) (growth level : Nat) (held : List Nat) :
    goalOf c growth level held ≤ c.limit growth level := by
  simp only [goalOf]
  split
  · exact Nat.le_refl _
  · exact Nat.min_le_left _ _

/-- The share that the levels below give, the one next to the goal's level first. `goalOf` starts at
the deepest one that is not empty, which gives the same. -/
def shareOf (growth : Nat) (deeper : List Nat) : Nat :=
  deeper.foldr (fun bytes share => max share bytes / growth) 0

theorem foldl_dropWhile_zero (growth : Nat) (l : List Nat) :
    (l.dropWhile (· == 0)).foldl (fun share bytes => max share bytes / growth) 0 =
      l.foldl (fun share bytes => max share bytes / growth) 0 := by
  induction l with
  | nil => rfl
  | cons a rest ih =>
    by_cases h : a = 0
    · subst h; simpa using ih
    · simp [h]

theorem shareOf_mono (growth : Nat) : ∀ (l1 l2 : List Nat),
    (∀ i, l1.getD i 0 ≤ l2.getD i 0) → shareOf growth l1 ≤ shareOf growth l2 := by
  intro l1
  induction l1 with
  | nil => intro l2 _; simp [shareOf]
  | cons a rest ih =>
    intro l2 h
    have h0 := h 0
    cases l2 with
    | nil =>
      have hr := ih [] (fun i => by simpa using h (i + 1))
      simp only [shareOf, List.foldr_cons, List.foldr_nil, List.getD_cons_zero,
        List.getD_nil] at *
      exact Nat.le_trans (Nat.div_le_self _ _) (by omega)
    | cons b rest2 =>
      have hr := ih rest2 (fun i => by simpa using h (i + 1))
      simp only [shareOf, List.foldr_cons, List.getD_cons_zero] at *
      exact Nat.div_le_div_right (by omega)

theorem dropWhile_zero_ne_nil {l : List Nat} {a : Nat} (hm : a ∈ l) (hz : a ≠ 0) :
    l.dropWhile (· == 0) ≠ [] := by
  induction l with
  | nil => simp at hm
  | cons b rest ih =>
    by_cases h : b = 0
    · subst h
      have : a ∈ rest := by
        rcases List.mem_cons.mp hm with e | e
        · contradiction
        · exact e
      simpa using ih this
    · simp [h]

/-- `goalOf` once a deeper level holds something. -/
theorem goalOf_of_deeper (c : Config) (growth level : Nat) (held : List Nat)
    (h : ∃ j, level < j ∧ held.getD (j - 1) 0 ≠ 0) :
    goalOf c growth level held =
      min (c.limit growth level) (max (max (shareOf growth (held.drop level)) c.level1)
        (held.getD (level - 1) 0 - c.shed)) := by
  have hne : (held.drop level).reverse.dropWhile (· == 0) ≠ [] := by
    obtain ⟨j, hj, hz⟩ := h
    by_cases hl : j - 1 < held.length
    · refine dropWhile_zero_ne_nil (a := held[j - 1]) ?_ ?_
      · rw [List.mem_reverse, List.mem_drop_iff_getElem]
        exact ⟨j - 1 - level, by omega, by congr 1; omega⟩
      · simpa [List.getD_eq_getElem?_getD, hl] using hz
    · simp [List.getD_eq_getElem?_getD, List.getElem?_eq_none (Nat.le_of_not_lt hl)] at hz
  have hs : shareOf growth (held.drop level) =
      ((held.drop level).reverse.dropWhile (· == 0)).foldl
        (fun share bytes => max share bytes / growth) 0 := by
    rw [foldl_dropWhile_zero, List.foldl_reverse]; rfl
  rw [hs]
  simp only [goalOf]

/-- **Bytes that move into deeper levels never lower a goal,** also when they are the first that a
level gets. So a level that has just come into use cannot make the ones above it shed what they had
room for a cycle ago. A level counts as empty where a list has no number for it.

It needs a deeper level that holds something already. With none, a level has its whole limit, and the
first table below it does lower its goal. It needs neither `Config.Valid` nor a growth factor of 2. -/
theorem goalOf_mono_deeper (c : Config) (growth level : Nat) (h1 h2 : List Nat)
    (same : h1.getD (level - 1) 0 = h2.getD (level - 1) 0)
    (some : ∃ j, level < j ∧ h1.getD (j - 1) 0 ≠ 0)
    (more : ∀ j, level < j → h1.getD (j - 1) 0 ≤ h2.getD (j - 1) 0) :
    goalOf c growth level h1 ≤ goalOf c growth level h2 := by
  have some2 : ∃ j, level < j ∧ h2.getD (j - 1) 0 ≠ 0 := by
    obtain ⟨j, hj, hz⟩ := some
    exact ⟨j, hj, by have := more j hj; omega⟩
  have hs := shareOf_mono growth (h1.drop level) (h2.drop level) (fun i => by
    have := more (level + i + 1) (by omega)
    simpa [List.getD_eq_getElem?_getD, List.getElem?_drop] using this)
  rw [goalOf_of_deeper c growth level h1 some, goalOf_of_deeper c growth level h2 some2, same]
  omega

/-- What `Config.grown_for` returns: the least factor from the configured one on that gives the
deepest level room for `bytes`. -/
def isGrown (c : Config) (bytes growth : Nat) : Bool :=
  c.growth ≤ growth && bytes ≤ c.limit growth c.levels &&
    (growth == c.growth || c.limit (growth - 1) c.levels < bytes)

/-! ## Comparison with the code

Each line of the file has the fields of a `Config`, what the code was given, and what it returned.
`engine/tests/proof_tests.blood` writes them. -/

def inOrder : Nat → List Table → Bool
  | _, [] => true
  | h, s :: rest => h ≤ s.low + 1 && h ≤ s.high && s.low ≤ s.high && inOrder s.high rest

theorem inOrder_iff : ∀ (tables : List Table) (h : Nat), inOrder h tables = true ↔ InOrder h tables
  | [], _ => by simp [inOrder, InOrder]
  | s :: rest, h => by simp [inOrder, InOrder, inOrder_iff rest, and_assoc]

def numbers (text : String) : List Nat :=
  (text.splitOn " ").filterMap String.toNat?

def tablesOf : List Nat → List Table
  | bytes :: entries :: deletes :: low :: high :: rest =>
    ⟨bytes, entries, deletes, low, high⟩ :: tablesOf rest
  | _ => []

def chosenOf (count : Nat) (taken : List Group) : List Nat :=
  (List.range count).map fun i => if taken.any (fun g => g.low ≤ i && i < g.high) then 1 else 0

def levelsOf (c : Config) : List Nat := (List.range c.levels).map (· + 1)

/-- Whether the model agrees with what the code did. -/
def agrees (line : String) : Bool :=
  match (line.splitOn "|").map numbers with
  | [[0, m, r, t, l, g, n], [bytes, steps], growth :: got] =>
    let c : Config := ⟨m, r, t, l, g, n⟩
    isGrown c bytes growth &&
      got == [c.largest, c.shed, c.work growth, c.recordWork growth steps] ++ (levelsOf c).map (c.limit growth) ++
        (levelsOf c).map (c.tablesMax growth)
  | [[1, m, r, t, l, g, n], level :: held, [goal]] =>
    goalOf ⟨m, r, t, l, g, n⟩ g level held == goal
  | [[2, m, r, t, l, g, n], [level, goal], tables, below, chosen] =>
    let c : Config := ⟨m, r, t, l, g, n⟩
    let tables := tablesOf tables
    let taken := choose (c.work g) goal (c.tablesMax g level) c.largest tables below
    inOrder 0 tables && tables.all (fun t => 0 < t.bytes && t.bytes ≤ c.largest) &&
      below.all (· ≤ c.largest) && chosenOf tables.length taken == chosen
  | [[3, work, progress], [first, second]] =>
    dueOf 4096 28672 work progress == first && dueOf 32768 32768 work progress == second
  | _ => false

end Budget

def main (args : List String) : IO UInt32 := do
  let lines := (← IO.FS.lines args.head!).toList
  let wrong := lines.filter (!Budget.agrees ·)
  for line in wrong.take 3 do IO.eprintln s!"the model disagrees: {line}"
  IO.println s!"{lines.length} results of the code compared, {wrong.length} differ"
  return if wrong.isEmpty && 1000 ≤ lines.length then 0 else 1

#print axioms Budget.bounded_while_growing
#print axioms Budget.bounded_always
#print axioms Budget.sheds_of_choose
#print axioms Budget.choose_cost
#print axioms Budget.record_within
#print axioms Budget.goalOf_mono_deeper
