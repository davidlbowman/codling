import { useState } from 'react'
import { Button, Text, TextInput, View } from 'react-native'
import { signIn, type Session } from './session'

export function LoginScreen({ onSession }: { onSession(session: Session): void }) {
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [isError, setIsError] = useState(false) //~
  const [errorText, setErrorText] = useState('') //~

  const submit = () => {
    setIsSubmitting(true)
    setIsError(false)
    setErrorText('')
    signIn(email, password)
      .then(onSession)
      .catch((reason: Error) => {
        setIsError(true)
        setErrorText(reason.message)
      })
      .finally(() => setIsSubmitting(false))
  }

  return (
    <View>
      <TextInput value={email} onChangeText={setEmail} />
      <TextInput value={password} onChangeText={setPassword} secureTextEntry />
      <Button title="Sign in" disabled={isSubmitting} onPress={submit} />
      {isError && <Text>{errorText}</Text>}
    </View>
  )
}
