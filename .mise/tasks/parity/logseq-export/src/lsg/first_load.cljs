(ns lsg.first-load
  "Export a graph with Logseq 0.10.15's publishing code, from the database the Logseq app
  builds when it first loads the graph.

  `logseq.tasks.dev.publishing` parses the graph with `logseq.graph-parser.cli/parse-graph`,
  which saves each file before it reads the next. The app saves files in batches instead
  (`parse-files-and-create-default-files-inner!` in `src/main/frontend/handler/repo.cljs` at
  the `0.10.15` tag): it parses each file against the database as it stood before the batch,
  saves the batch after every 100th file and after each whiteboard, and leaves out a file
  whose page title an earlier file in the load already has. Within a batch, the last file
  that refers to a page spells it. This namespace repeats that loop, so the export shows the
  page titles the app shows."
  (:require ["fs" :as fs]
            ["path" :as node-path]
            [clojure.edn :as edn]
            [clojure.string :as string]
            [datascript.core :as d]
            [logseq.common.config :as common-config]
            [logseq.common.graph :as common-graph]
            [logseq.db :as ldb]
            [logseq.graph-parser :as graph-parser]
            [logseq.graph-parser.config :as gp-config]
            [logseq.graph-parser.util :as gp-util]
            [logseq.publishing :as publishing]))

(defn- read-config [dir]
  (let [file (node-path/join dir "logseq" "config.edn")]
    (if (fs/existsSync file)
      (-> file fs/readFileSync str edn/read-string)
      {})))

(defn- app-ignored?
  "The paths `remove-ignore-files` in `src/main/frontend/handler/web/nfs.cljs` drops when the
  app opens or re-indexes a graph, by `ignored-path?` in `src/main/frontend/util/fs.cljs`.
  That namespace needs the app, so its rules are repeated here for a relative path."
  [path]
  (let [names ["." ".recycle" "node_modules" "logseq/bak" "logseq/version-files"
               "logseq/graphs-txid.edn"]]
    (or (string/includes? path ".git/")
        (some #(string/starts-with? path %) names)
        (some #(string/includes? path (str % "/")) names))))

(defn- graph-files
  "The files the app reads, in the order it reads them, each with its path relative to the
  garden in Unicode normalization form C, as the app keeps it. The parser checks that path:
  `get-page-name` in `logseq.graph-parser.extract` titles a file whose path starts with
  `pages/contents.` as `Contents`, and an absolute path never starts so. The export finds
  assets from the garden folder, not from these paths."
  [dir config]
  (->> (common-graph/get-files dir)
       (map #(hash-map :file/path (.normalize (node-path/relative dir %) "NFC") ::absolute %))
       (remove #(app-ignored? (:file/path %)))
       (#(common-config/remove-hidden-files % config :file/path))
       graph-parser/filter-files
       (mapv (fn [{::keys [absolute] :as file}]
               {:file/path (:file/path file)
                :file/content (str (fs/readFileSync absolute))}))))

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

(defn -main
  [& args]
  (when (< (count args) 3)
    (println "Usage: $0 STATIC-DIR GRAPH-DIR OUT-DIR")
    (js/process.exit 1))
  (let [[static-dir graph-dir output-path]
        (map #(if (node-path/isAbsolute %) % (node-path/resolve ".." %)) args)
        graph-dir (node-path/resolve graph-dir)
        config (read-config graph-dir)
        conn (ldb/start-conn)
        files (graph-files graph-dir config)]
    (println "Parsing" (count files) "files in the app's batches...")
    (load-like-the-app conn files config)
    (publishing/export @conn static-dir graph-dir output-path
                       {:repo-config config :ui/theme "dark" :ui/radix-color :purple
                        :dev? (contains? (set args) "--dev")})))
