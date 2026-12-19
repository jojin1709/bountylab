import { error } from '@sveltejs/kit';
import { allLabs, labById } from '$lib/labs';

// Prerender one page per lab.
export function entries() {
  return allLabs().map((lab) => ({ id: lab.id }));
}

export function load({ params }: { params: { id: string } }) {
  const lab = labById(params.id);
  if (!lab) error(404, 'lab not found');
  return { lab };
}
