; Serialized mailbox resize transaction; unit-size slots, mathematical integers.
; No concurrent mutators, escaped references, allocator overhead, or timing claim.
(set-logic QF_LIA)
(declare-const budget Int)
(declare-const other Int)
(declare-const old Int)
(declare-const requested Int)
(declare-const occupied Int)
(declare-const adaptive Bool)
(declare-const closed Bool)
(declare-const copied Bool)
(assert (and (>= other 0) (> old 0) (>= occupied 0)
  (<= occupied old) (<= (+ other old) budget)))
(define-fun admitted () Bool (and adaptive (not closed) (> requested 0)
  (distinct requested old) (>= requested occupied)
  (<= requested (- budget other old))))
(define-fun publish () Bool (and admitted copied))
(define-fun peak () Int (+ other old (ite admitted requested 0)))
(define-fun final-capacity () Int (ite publish requested old))
; Simultaneous old and new backing must fit.
(push)(assert (> peak budget))(check-sat)(pop)
; Neither success nor rollback loses queue capacity.
(push)(assert (< final-capacity occupied))(check-sat)(pop)
; No policy change after closure or under fixed policy.
(push)(assert (and publish (or closed (not adaptive))))(check-sat)(pop)
; Failed copy preserves original capacity.
(push)(assert (and (not copied) (distinct final-capacity old)))(check-sat)(pop)
; Final charge also fits.
(push)(assert (> (+ other final-capacity) budget))(check-sat)(pop)
; Mutant: checking only final capacity permits transient overcommit.
(push)(assert (and adaptive (not closed) (> requested 0)
  (distinct requested old) (>= requested occupied)
  (<= (+ other requested) budget) (> (+ other old requested) budget)))
(check-sat)(pop)
; Mutant: omitting occupancy check permits a destructive shrink.
(push)(assert (and adaptive (not closed) (> requested 0)
  (< requested occupied) (<= (+ other old requested) budget)))
(check-sat)(pop)
; Nonvacuity: exact peak-bound success is possible.
(push)(assert (and publish (= peak budget)))(check-sat)(pop)
