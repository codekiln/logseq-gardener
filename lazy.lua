-- lazy.nvim adds these specs beside the plugin's own spec when it installs the plugin.
return {
  -- blink.cmp's Path source stays out of a Logseq graph buffer, where the server completes asset links.
  -- `optional` adds nothing when blink.cmp is not installed.
  {
    "saghen/blink.cmp",
    optional = true,
    opts = {
      sources = {
        providers = {
          path = {
            enabled = function()
              return require("lsg.completion").path_enabled()
            end,
          },
          -- After `:Lsg page `, the command line's menu lists the server's names for the whole
          -- typed name, in the server's order.
          cmdline = {
            override = {
              get_completions = function(source, context, callback)
                return require("lsg.completion").cmdline(source, context, callback)
              end,
            },
          },
          -- Markdown snippets stay out too, so Enter ends a block instead of inserting one.
          snippets = {
            enabled = function()
              return require("lsg.completion").snippets_enabled()
            end,
          },
        },
      },
    },
  },
  -- Sources that list plain words, such as blink.cmp's Buffer source, stay out of a Logseq graph
  -- buffer too, so the menu lists only the server's pages, tags and properties, as Logseq does. A
  -- function, so it sees the sources that LazyVim and the specs before it added.
  {
    "saghen/blink.cmp",
    optional = true,
    opts = function(_, opts)
      opts.sources = opts.sources or {}
      opts.sources.providers = opts.sources.providers or {}
      opts.sources.providers.buffer = opts.sources.providers.buffer or {}
      require("lsg.completion").hide_word_sources(opts.sources.providers)
    end,
  },
  -- LazyVim's markdownlint linter stays out of a Logseq graph's buffers. `condition` is LazyVim's setting
  -- for turning a linter off by context; nvim-lint alone ignores it.
  {
    "mfussenegger/nvim-lint",
    optional = true,
    opts = {
      linters = {
        ["markdownlint-cli2"] = {
          condition = function(ctx)
            return require("lsg.exclude").lint_enabled(ctx)
          end,
        },
      },
    },
  },
}
