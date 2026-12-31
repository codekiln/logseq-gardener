// A Clear button for the live web view, which a garden lists in :lsg/live-plugins: each block
// that starts with `Scratch:` gets a button that empties the block back to `Scratch:` in the
// Neovim buffer.
export default {
  id: 'scratch-clear',
  apiVersion: 1,
  setup(host) {
    if (!host.edit) return;
    const add = (item, signal) => {
      if (!item.textContent.trim().startsWith('Scratch:')) return;
      const button = host.document.createElement('button');
      button.textContent = 'Clear';
      button.addEventListener('click', async () => {
        const result = await host.edit({ block: host.block(item), content: 'Scratch:' });
        if (!result.landed) console.warn('scratch-clear:', result.reason);
      }, { signal });
      item.append(button);
    };
    host.onPageChanged(({ blocks }) => {
      for (const { element, signal } of blocks) if (element) add(element, signal);
    });
    return host.onPageAdopted(({ main, signal }) => {
      for (const item of main.querySelectorAll('li[data-lsg-line]')) add(item, signal);
    });
  },
};
