;; Print test cases for lsg's flashcard scheduler by running Logseq 0.10.15's own scheduling
;; functions. The script reads them word for word from srs.cljs, whose path is the first
;; argument, and evaluates them here. It replaces only `learning-fraction` and
;; `initial-interval`, which in Logseq read the running app's config, with versions that read
;; `settings` below.
(ns replay
  (:require ["fs" :as fs]
            [clojure.string :as string]
            [nbb.core :refer [load-string]]
            [promesa.core :as p]))

(def source (str (fs/readFileSync (first *command-line-args*) "utf8")))

(def algorithm
  (let [start (string/index-of source "(defn- fix-2f")
        end (string/index-of source ";;; card protocol")]
    (subs source start end)))

(def settings (atom {:fraction 0.5 :initial 4}))

(def prelude
  "(ns srs)
   (defn- learning-fraction [] (:fraction @replay/settings))
   (defn- initial-interval [] (:initial @replay/settings))")

(defn matrix->rows [m]
  (vec (for [[n row] m [ef of] row] [n ef of])))

;; Each history: settings, then scores applied in turn to one card, sharing one matrix across
;; histories that run under the same settings, as one graph's reviews do.
(def histories
  [[{:fraction 0.5 :initial 4} [5 5 5 5 5 5]]
   [{:fraction 0.5 :initial 4} [3 3 5 1 5 3 5 5]]
   [{:fraction 0.5 :initial 4} [1 1 3 5 5 1 3 3 5]]
   [{:fraction 0.5 :initial 4} [5 3 5 3 5 3 5 3]]
   [{:fraction 0.5 :initial 4} [5 5 1 5 5 5 3 5 5 5]]
   [{:fraction 0.3 :initial 2} [5 5 3 1 5 5 5]]
   [{:fraction 0.3 :initial 2} [3 5 5 5 1 3 5]]
   [{:fraction 0.9 :initial 6} [5 3 1 5 5 5 5 3]]])

(p/let [next-interval (load-string (str prelude "\n" algorithm "\nnext-interval"))]
  (let [cases (atom [])
        matrices (atom {})]
    (doseq [[s scores] histories]
      (reset! settings s)
      (loop [[q & more] scores
             card {:interval -1 :repeats 0 :ef 2.5}]
        (when q
          (let [m (get @matrices s)
                [i r ef m'] (next-interval (:interval card) (:repeats card) (:ef card) q m)]
            (swap! cases conj {:fraction (:fraction s) :initial (:initial s)
                               :interval (:interval card) :repeats (:repeats card) :ef (:ef card)
                               :score q :matrix (matrix->rows m)
                               :next {:interval i :repeats r :ef ef :matrix (matrix->rows m')}})
            (swap! matrices assoc s m')
            (recur more {:interval i :repeats r :ef ef})))))
    (println (js/JSON.stringify (clj->js @cases)))))
