export function formatEta(seconds: number | null | undefined): string {
  if (seconds === null || seconds === undefined || !Number.isFinite(seconds) || seconds < 0) {
    return "";
  }
  const whole = Math.floor(seconds);
  if (whole < 60) {
    return `${whole} sec`;
  }
  const minutes = Math.floor(whole / 60);
  const secs = whole % 60;
  if (minutes < 60) {
    return `${minutes} min ${secs} sec`;
  }
  const hours = Math.floor(minutes / 60);
  const mins = minutes % 60;
  return `${hours} hr ${mins} min`;
}
