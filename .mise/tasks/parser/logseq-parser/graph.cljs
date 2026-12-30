;; Parse a graph folder with Logseq's file graph parser, reading its logseq/config.edn as
;; Logseq does, and write its pages and blocks as JSON.
;;
;; Usage: nbb-logseq --classpath <graph-parser/src:db/src:common/src> graph.cljs <graph> <output>
;;
;; The files are the ones logseq.graph-parser.cli/parse-graph reads, named by their path
;; relative to the graph folder, as Logseq desktop names them (frontend.fs/get-files).
;; They are loaded as the Logseq app loads a graph the first time, not one file at a time as
;; parse-graph does (`parse-files-and-create-default-files-inner!` in
;; src/main/frontend/handler/repo.cljs at the 0.10.15 tag): each file is parsed against the
;; database as it stood before the batch, the batch is saved after every 100th file and
;; after each whiteboard, and a file whose page title an earlier file already has is left
;; out. Within a batch, the last file that refers to a page spells it.
;; .mise/tasks/parity/logseq-export/src/lsg/first_load.cljs loads the export the same way.
;; Pages carry the fields of the current-og-relationships experiment, so
;; ../og_relationship_fixtures.py can project them. Blocks are listed page by page in
;; outline order.
(ns gardener.graph
  (:require ["fs" :as fs]
            ["path" :as path]
            [clojure.edn :as edn]
            [datascript.core :as d]
            [logseq.common.config :as common-config]
            [logseq.common.graph :as common-graph]
            [logseq.db :as ldb]
            [logseq.graph-parser :as graph-parser]
            [logseq.graph-parser.config :as gp-config]
            [logseq.graph-parser.util :as gp-util]))

(defn- file-page-name
  "The page the parsed file holds, as the app finds it to skip a second file with the same
  title."
  [path tx]
  (some (fn [x]
          (when (and (map? x) (:block/original-name x)
                     (= path (:file/path (:block/file x))))
            (:block/name x)))
        tx))

(defn- load-like-the-app [conn files config]
  (let [extract-options {:date-formatter (gp-config/get-date-formatter config)
                         :user-config config
                         :filename-format (or (:file/name-format config) :legacy)
                         :extracted-block-ids (atom #{})
                         :verbose false}]
    (loop [files (map-indexed vector files)
           tx []
           page-names #{}]
      (if-let [[index {:file/keys [path content]}] (first files)]
        (let [whiteboard? (gp-config/whiteboard? path)
              options {:extract-options (assoc extract-options :block-pattern
                                               (gp-config/get-block-pattern (gp-util/get-format path)))
                       :skip-db-transact? (not whiteboard?)
                       :new-graph? true
                       :from-disk? true}
              result (:tx (graph-parser/parse-file conn path content options))
              page-name (when-not whiteboard? (file-page-name path result))
              repeated? (and page-name (contains? page-names page-name))
              tx (if (or whiteboard? repeated?) tx (into tx result))
              page-names (cond-> page-names (and page-name (not repeated?)) (conj page-name))
              tx (if (or whiteboard? (zero? (rem (inc index) 100)))
                   (do (d/transact! conn tx {:from-disk? true}) [])
                   tx)]
          (recur (rest files) tx page-names))
        (when (seq tx) (d/transact! conn tx {:from-disk? true}))))))

(let [[graph output] (vec *command-line-args*)
      graph (path/resolve graph)
      config-file (path/join graph "logseq/config.edn")
      config (if (fs/existsSync config-file) (edn/read-string (str (fs/readFileSync config-file))) {})
      files (->> (common-graph/get-files graph)
                 ;; Logseq's filter-files treats any path that contains journals/ as a journal and
                 ;; reads journals in reverse order. Give it paths relative to the graph, as Logseq
                 ;; desktop does, so the name of the folder above the graph can't change the order.
                 (map #(hash-map :file/path (path/relative graph %)))
                 graph-parser/filter-files
                 (#(common-config/remove-hidden-files % config :file/path))
                 (mapv #(assoc % :file/content (str (fs/readFileSync (path/join graph (:file/path %)))))))
      conn (ldb/start-conn)
      _ (load-like-the-app conn files config)
      db @conn
      content-blocks (d/q '[:find [(pull ?e [*]) ...] :where [?e :block/content]] db)
      file-of (fn [e] (when-let [f (:block/file e)] (:file/path (d/entity db (:db/id f)))))
      label (fn [ref] (let [e (d/entity db (:db/id ref))]
                        (or (:block/name e) (some-> (:block/uuid e) str) "unresolved")))
      block-target? (fn [ref] (not (:block/name (d/entity db (:db/id ref)))))
      ;; Pages named only by an alias can lack a UUID, so pages are found by name.
      pages (->> (d/q '[:find [(pull ?e [*]) ...] :where [?e :block/name]] db)
                 (map (fn [e] {:name (:block/name e)
                               :original-name (:block/original-name e)
                               :file (file-of e)
                               :aliases (vec (sort (map label (:block/alias e))))
                               :namespace (when (:block/namespace e) (label (:block/namespace e)))
                               :properties (vec (sort (map name (keys (:block/properties e)))))
                               :journal? (boolean (:block/journal? e))
                               :journal-day (:block/journal-day e)}))
                 (sort-by :name)
                 vec)
      children (group-by #(get-in % [:block/parent :db/id]) content-blocks)
      ;; A block's first child has the block as its left neighbour; each later child has
      ;; its previous sibling.
      outline (fn outline [parent-id]
                (let [by-left (into {} (map (juxt #(get-in % [:block/left :db/id]) identity)
                                            (get children parent-id)))]
                  (loop [left parent-id acc []]
                    (if-let [child (get by-left left)]
                      (recur (:db/id child) (into (conj acc child) (outline (:db/id child))))
                      acc))))
      blocks (->> pages
                  (filter :file)
                  (mapcat (fn [{page-name :name file :file}]
                            (map-indexed
                             (fn [position e]
                               {:file file
                                :position position
                                :content (:block/content e)
                                :uuid (str (:block/uuid e))
                                :pre-block? (boolean (:block/pre-block? e))
                                :collapsed? (boolean (:block/collapsed? e))
                                :refs (vec (sort (map label (:block/refs e))))
                                :block-refs (vec (sort (map label (filter block-target? (:block/refs e)))))
                                :properties (vec (sort (map name (keys (:block/properties e)))))
                                :properties-text-values (:block/properties-text-values e)})
                             (outline (:db/id (d/entity db [:block/name page-name]))))))
                  vec)]
  (fs/writeFileSync output (js/JSON.stringify (clj->js {:pages pages :blocks blocks}) nil 2)))
