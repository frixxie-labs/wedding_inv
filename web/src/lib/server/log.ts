/**
 * JSON-line logs on stdout. The field names match the API's `tracing` output
 * (`timestamp`, `level`, `message`), so VictoriaLogs maps them to `_time` and
 * `_msg` and both services can be queried the same way.
 */
export type Level = 'INFO' | 'WARN' | 'ERROR';
export type Fields = Readonly<Record<string, unknown>>;

export function logLine(level: Level, message: string, fields: Fields = {}, now = new Date()) {
	return JSON.stringify({ ...fields, timestamp: now.toISOString(), level, message });
}

export function log(level: Level, message: string, fields?: Fields): void {
	const line = logLine(level, message, fields);
	if (level === 'ERROR') console.error(line);
	else console.log(line);
}

/** Only the route template is logged, never the URL: invitation paths carry tokens. */
export function requestFields(event: { request: Request; route: { id: string | null } }): Fields {
	return { method: event.request.method, route: event.route.id ?? '<unmatched>' };
}

const tokenPattern = /[A-Za-z0-9_-]{43}/g;

/** For free text such as error messages, which may quote a URL. */
export function redactTokens(text: string): string {
	return text.replace(tokenPattern, '[token]');
}
