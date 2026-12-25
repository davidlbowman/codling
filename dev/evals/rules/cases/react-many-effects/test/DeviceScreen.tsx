import { useEffect, useState } from 'react'
import { Text, View } from 'react-native'
import { useAtom } from 'jotai'
import { connectionAtom, deviceAtom } from './atoms'
import { bluetooth } from './bluetooth'

export function DeviceScreen({ serial }: { serial: string }) {
  const [device, setDevice] = useAtom(deviceAtom)
  const [connection, setConnection] = useAtom(connectionAtom)
  const [battery, setBattery] = useState<number>()

  useEffect(() => {
    bluetooth.find(serial).then(setDevice)
  }, [serial])

  useEffect(() => { //~
    if (!device) return
    device.connect().then(setConnection)
    return () => setConnection(null)
  }, [device])

  useEffect(() => { //~
    if (!connection) return
    return connection.watch('battery', setBattery)
  }, [connection])

  return (
    <View>
      <Text>{device?.name ?? 'Searching'}</Text>
      <Text>{battery === undefined ? '' : `${battery}%`}</Text>
    </View>
  )
}
