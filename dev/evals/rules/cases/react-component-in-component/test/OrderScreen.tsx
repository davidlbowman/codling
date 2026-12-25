import { useState } from 'react'
import { FlatList, Pressable, Text, View } from 'react-native'

type Line = { sku: string; name: string; qty: number }

export function OrderScreen({ lines }: { lines: Line[] }) {
  const [picked, setPicked] = useState<string[]>([])

  const Separator = () => <View style={{ height: 1, backgroundColor: '#ddd' }} /> //~
  const toggle = (sku: string) =>
    setPicked((now) => (now.includes(sku) ? now.filter((s) => s !== sku) : [...now, sku]))

  return (
    <FlatList
      data={lines}
      keyExtractor={(line) => line.sku}
      ItemSeparatorComponent={Separator}
      ListEmptyComponent={() => <Text>Nothing to pick</Text>} //~
      renderItem={({ item }) => (
        <Pressable onPress={() => toggle(item.sku)}>
          <Text>
            {item.qty} x {item.name} {picked.includes(item.sku) ? 'done' : ''}
          </Text>
        </Pressable>
      )}
    />
  )
}
