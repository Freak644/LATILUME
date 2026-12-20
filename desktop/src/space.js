function size(bytes) {
  const units = ['B', 'kB', 'MB', 'GB', 'TB', 'PB'];
  let index = 0;
  while (bytes >= 1000 && index < units.length - 1) {
    bytes /= 1000;
    index++;
  }
  return Number(bytes.toFixed(1)) + ' ' + units[index];
}

export function describeSpace(data) {
  if (!data || !Number.isFinite(data.available) || !Number.isFinite(data.total)
      || data.total <= 0 || data.available < 0 || data.available > data.total) return null;
  return {
    label: size(data.available) + ' available of ' + size(data.total),
    percent: Math.round(data.available / data.total * 100),
  };
}
