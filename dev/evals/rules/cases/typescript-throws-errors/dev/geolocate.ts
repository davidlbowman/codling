const denied = 1

export function whereAmI(timeout = 5_000): Promise<GeolocationCoordinates> {
  const { promise, resolve, reject } = Promise.withResolvers<GeolocationCoordinates>()

  if (!('geolocation' in navigator)) {
    reject('This browser does not know where it is') //~
    return promise
  }

  navigator.geolocation.getCurrentPosition(
    (position) => resolve(position.coords),
    (error) => {
      if (error.code === denied) reject(null) //~
      else reject(new Error(error.message))
    },
    { timeout, maximumAge: 60_000 },
  )

  return promise
}

export async function city(lookup: (at: GeolocationCoordinates) => Promise<string>) {
  try {
    return await lookup(await whereAmI())
  } catch (error) {
    if (error === null) return undefined
    throw error
  }
}
