import { useEffect, useState } from 'react'
import { request, gql } from 'graphql-request'

const REPOSITORIES = gql`
  query Repositories($owner: String!) {
    repositories(owner: $owner) {
      name
      stars
    }
  }
`

type Repository = { name: string; stars: number }

export function Repositories({ owner }: { owner: string }) {
  const [list, setList] = useState<Repository[]>()

  const load = () =>
    request<{ repositories: Repository[] }>('/graphql', REPOSITORIES, { owner }).then((data) =>
      setList(data.repositories),
    )

  useEffect(() => { //~
    const timer = setInterval(load, 30_000)
    load()
    return () => clearInterval(timer)
  }, [owner])

  return <p>{list ? list.map((r) => `${r.name} (${r.stars})`).join(', ') : 'Loading'}</p>
}
