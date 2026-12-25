type Profile = { name: string; website: string; bio: string }

const isWeb = (url: string) => URL.canParse(url) && ['http:', 'https:'].includes(new URL(url).protocol)

export function ProfileLinks({ profile }: { profile: Profile }) {
  return (
    <address>
      <p>{profile.bio}</p>
      {isWeb(profile.website) ? <a href={profile.website}>{profile.name}</a> : <span>{profile.name}</span>}
    </address>
  )
}

export function ProfileCard({ profile }: { profile: Profile }) {
  const markup = { __html: profile.bio.length }
  return (
    <div title={`innerHTML of ${profile.name}`}>
      <strong>{markup.__html} letters</strong>
      <ProfileLinks profile={profile} />
    </div>
  )
}
