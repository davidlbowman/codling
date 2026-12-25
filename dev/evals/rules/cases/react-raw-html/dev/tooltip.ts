type Place = { name: string; address: string }

const layer = document.getElementById('tooltips')!

export function showTooltip(place: Place, x: number, y: number) {
  const box = document.createElement('div')
  box.style.left = `${x}px`
  box.style.top = `${y}px`
  box.innerHTML = `<b>${place.name}</b><br>${place.address}` //~
  layer.appendChild(box)
  return () => box.remove()
}

export function addToLegend(label: string) {
  const legend = document.querySelector('#legend')
  legend?.insertAdjacentHTML('beforeend', '<li>' + label + '</li>') //~
}

export function clearTooltips() {
  layer.textContent = ''
}
