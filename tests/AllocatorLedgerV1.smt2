; Serialized selected-slot transition with arbitrary other charged bytes.
; 0 free, 1 reserved, 2 backed, 3 physically dropped or aborted.
; Physical drop and authenticated token issuance remain assumptions.
(set-logic QF_LIA)
(declare-const cap Int)
(declare-const other Int)
(declare-const gen Int)
(declare-const maxgen Int)
(declare-const phase Int)
(declare-const bytes Int)
(declare-const token Int)
(declare-const request Int)
(declare-const op Int)
(define-fun inv ((p Int) (g Int) (b Int)) Bool
 (and (<= 0 p) (<= p 3) (<= 0 g) (<= g maxgen)
      (ite (= p 0) (= b 0) (and (> b 0) (> g 0)))
      (<= (+ other b) cap)))
(assert (and (> cap 0) (<= cap 9223372036854775807)
 (<= 0 other) (<= other cap) (> maxgen 0) (inv phase gen bytes)))
(define-fun reserve () Bool (and (= op 0) (= phase 0) (< gen maxgen)
 (> request 0) (<= request (- cap other bytes))))
(define-fun allocate () Bool (and (= op 1) (= token gen) (= phase 1)))
(define-fun abort () Bool (and (= op 2) (= token gen) (= phase 1)))
(define-fun drop () Bool (and (= op 3) (= token gen) (= phase 2)))
(define-fun refund () Bool (and (= op 4) (= token gen) (= phase 3)))
(define-fun next-phase () Int (ite reserve 1 (ite allocate 2 (ite (or abort drop) 3 (ite refund 0 phase)))))
(define-fun next-gen () Int (ite reserve (+ gen 1) gen))
(define-fun next-bytes () Int (ite reserve request (ite refund 0 bytes)))
; Induction step and base case.
(push)(assert (not (inv 0 0 0)))(check-sat)(pop)
(push)(assert (not (inv next-phase next-gen next-bytes)))(check-sat)(pop)
; Stale tokens must not mutate state.
(push)(assert (and (distinct op 0) (distinct token gen)
 (or (distinct next-phase phase) (distinct next-gen gen) (distinct next-bytes bytes))))(check-sat)(pop)
; Release only after physical drop or allocation abort.
(push)(assert (and (< next-bytes bytes) (distinct phase 3)))(check-sat)(pop)
; A free slot cannot refund twice.
(push)(assert (and (= op 4) (= phase 0) (distinct bytes next-bytes)))(check-sat)(pop)
; Generation never wraps and cannot be reused for a new reservation.
(push)(assert (or (< next-gen gen) (> next-gen maxgen) (and reserve (<= next-gen gen))))(check-sat)(pop)
; Mutation: stale token could refund a later generation.
(push)(assert (and (= op 4) (= phase 3) (distinct token gen) (> bytes 0)))(check-sat)(pop)
; Mutation: premature refund while storage is backed.
(push)(assert (and (= op 4) (= phase 2) (= token gen) (> bytes 0)))(check-sat)(pop)
; Nonvacuity: exact-cap reservation is possible.
(push)(assert (and reserve (= (+ other next-bytes) cap)))(check-sat)(pop)
