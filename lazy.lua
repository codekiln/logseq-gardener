-- lazy.nvim adds these specs beside the plugin's own spec when it installs the plugin.
return {
  -- blink.cmp's Path source stays out of a garden buffer, where the server completes asset links.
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
        },
      },
    },
  },
}
