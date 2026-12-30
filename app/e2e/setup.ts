import { execFileSync } from 'node:child_process';
import { ROOT, isOwnProgram } from './support/program';

/** So that nobody tests the program of yesterday. With nothing to build it takes less than a second. */
export default function setup(): void {
  if (isOwnProgram) execFileSync('cargo', ['build'], { cwd: ROOT, stdio: 'inherit' });
}
