import { execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { fileURLToPath } from 'node:url';

const manifest = fileURLToPath(new URL('../../api/Cargo.toml', import.meta.url));

/** Runs the admin CLI against the test database (DATABASE_URL). */
export function admin(...args: string[]): string {
	return execFileSync(
		'cargo',
		['run', '-q', '--manifest-path', manifest, '--bin', 'admin', '--', ...args],
		{
			encoding: 'utf8',
			env: process.env
		}
	);
}

/** Creates a synthetic invitation group and returns its token. */
export function createGroup(guests: { name: string; events: string[] }[]): {
	label: string;
	token: string;
} {
	const label = `e2e-${randomUUID()}`;
	const [first, ...rest] = guests;
	const output = admin(
		'group',
		'create',
		label,
		'--guest',
		first.name,
		...first.events.flatMap((e) => ['--event', e])
	);
	for (const guest of rest) {
		admin('guest', 'add', label, guest.name, ...guest.events.flatMap((e) => ['--event', e]));
	}
	const token = output.trim().split('/').pop() ?? '';
	return { label, token };
}
