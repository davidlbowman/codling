import { useCallback, useEffect, useState } from 'react'
import { listMembers, removeMember, type Member } from '../api/teams'

export function TeamMembers({ teamId }: { teamId: string }) {
  const [members, setMembers] = useState<Member[]>([])

  const refresh = useCallback(async () => {
    setMembers(await listMembers(teamId))
  }, [teamId])

  useEffect(() => { //~
    refresh()
  }, [refresh])

  async function remove(member: Member) {
    await removeMember(teamId, member.id)
    await refresh()
  }

  return (
    <ul>
      {members.map((member) => (
        <li key={member.id}>
          {member.name}
          <button onClick={() => remove(member)}>Remove</button>
        </li>
      ))}
    </ul>
  )
}
