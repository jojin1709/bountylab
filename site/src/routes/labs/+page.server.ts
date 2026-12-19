// Lab index, built at build time from every labs/<id>/lab.yml in the repo.
import { allLabs } from '$lib/labs';

export function load() {
  return { labs: allLabs() };
}
