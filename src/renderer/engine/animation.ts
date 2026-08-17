export function wrapOffset(value: number, loopWidth: number): number {
  if (loopWidth <= 0) {
    return 0;
  }
  return ((value % loopWidth) + loopWidth) % loopWidth;
}

export function rowOffset(
  elapsedMs: number,
  speedPxPerSecond: number,
  initialOffset: number,
  loopWidth: number,
): number {
  const elapsedSeconds = elapsedMs / 1000;
  return wrapOffset(elapsedSeconds * speedPxPerSecond + initialOffset, loopWidth);
}

export function rowOffsets(
  elapsedMs: number,
  speedPxPerSecond: number,
  initials: number[],
  loopWidth: number,
): number[] {
  return initials.map((initial) =>
    rowOffset(elapsedMs, speedPxPerSecond, initial, loopWidth),
  );
}
