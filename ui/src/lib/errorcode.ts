/**
 * Reduces an error to its code word and system error number. The remaining text
 * can contain file names and must not reach a problem report.
 */
export function errorCode(e: unknown): string {
  const text = String(e);
  const word = /^[a-z_]{1,40}(?=:|$)/.exec(text)?.[0] ?? (e instanceof Error ? e.name : 'unknown');
  const number = /\(os error (\d+)\)|\((-\d+)\)/.exec(text);
  return number ? `${word} ${number[1] ?? number[2]}` : word;
}
