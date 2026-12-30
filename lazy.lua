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
  -- In a Logseq graph buffer, turn off blink.cmp's Buffer source and the other sources that list
  -- plain words, so the menu lists only the server's pages, tags and properties, as Logseq does.
  -- `opts` is a function so that it runs after LazyVim and the specs above have added their
  -- sources, and can wrap each one.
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
  -- When Neovim starts with no file inside a Logseq garden, LazyVim's dashboard gains a section of
  -- the garden's entry points after its header. Outside a garden the section draws nothing.
  {
    "folke/snacks.nvim",
    optional = true,
    opts = function(_, opts)
      require("lsg.dashboard").extend(opts)
    end,
  },
}
