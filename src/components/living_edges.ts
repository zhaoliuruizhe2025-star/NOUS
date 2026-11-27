import { Mesh, MeshBasicMaterial, QuadraticBezierCurve3, TubeGeometry, Vector3 } from 'three';
import type { LivingRelation } from '../app/living_self';

/** Screen-visible geometry. Gaps distinguish an unconfirmed reading from authorization. */
export function createLivingEdge(from: Vector3, to: Vector3, relation: LivingRelation) {
  const direction = to.clone().sub(from);
  const middle = from.clone().add(to).multiplyScalar(.5);
  const bend = new Vector3(-direction.y, direction.x, .65).normalize().multiplyScalar(Math.min(.28, direction.length() * .11));
  const reported = relation.sourceType !== 'authorization';
  const geometry = new TubeGeometry(new QuadraticBezierCurve3(from.clone(), middle.add(bend), to.clone()), 24, reported ? .018 : .025, 5, false);
  if (reported) {
    const indices = Array.from(geometry.index!.array);
    // Each longitudinal segment has five radial quads; retain two, omit two.
    geometry.setIndex(indices.filter((_, index) => Math.floor(index / (5 * 6 * 2)) % 2 === 0));
  }
  const material = new MeshBasicMaterial({ color: reported ? 0x668773 : 0x365c49, opacity: .72, transparent: true, depthWrite: false });
  return { edge: new Mesh(geometry, material), relation, material, reported };
}
