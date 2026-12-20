// lsg first-party plugin page-maturity (logseq-gardener-docs/pages/lsg___Ref___First-Party-Plugins.md):
// a label under the page title naming the stage that the page's `maturity::` property gives. The
// entry holds `stage`: seedling, budding or evergreen. The stages and their descriptions follow
// Maggie Appleton, https://maggieappleton.com/garden-history.
export const STAGES = {
  seedling: ['Seedling', 'An early, rough note.'],
  budding: ['Budding', 'A note that has been revised and clarified.'],
  evergreen: ['Evergreen', 'A reasonably complete note that may still change.'],
};

/** The entry's stage as `{ stage, name, description }`, or null for a missing or unknown one. */
export function maturityStage(metadata) {
  const stage = metadata?.stage;
  if (typeof stage !== 'string' || !Object.hasOwn(STAGES, stage)) return null;
  const [name, description] = STAGES[stage];
  return { stage, name, description };
}

/** Add the label for `maturity` after the title in `main` and return it, or null. */
export function drawLabel(doc, main, maturity) {
  const heading = main?.querySelector(':scope > h1');
  if (!maturity || !heading) return null;
  const label = doc.createElement('p');
  label.className = `lsg-maturity lsg-maturity-${maturity.stage}`;
  label.title = maturity.description;
  const name = doc.createElement('span');
  name.className = 'lsg-maturity-stage';
  name.textContent = maturity.name;
  const description = doc.createElement('span');
  description.className = 'lsg-maturity-description';
  description.textContent = `: ${maturity.description}`;
  label.append(name, description);
  heading.after(label);
  return label;
}

export default {
  id: 'page-maturity',
  apiVersion: 1,
  setup(host) {
    let shown = null;
    const clear = () => shown?.remove();
    // A page without an entry gets `{}` and no label.
    const stop = host.onPageAdopted(({ main, metadata }) => {
      clear();
      shown = drawLabel(host.document, main, maturityStage(metadata));
    });
    return () => {
      stop();
      clear();
    };
  },
};
