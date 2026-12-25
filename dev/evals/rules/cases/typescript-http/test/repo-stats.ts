import { GraphQLClient, gql } from 'graphql-request';
import superagent from 'superagent';

const client = new GraphQLClient('https://code.example.com/graphql'); //~

const STARS = gql`
  query Stars($name: String!) {
    repository(name: $name) { stars }
  }
`;

interface Stars {
  repository: { stars: number } | null;
}

export async function stars(name: string): Promise<number> {
  const { repository } = await client.request<Stars>(STARS, { name }); //~
  return repository?.stars ?? 0;
}

export async function badge(name: string, color: string): Promise<string> {
  const response = await superagent //~
    .get('https://badges.example.com/svg')
    .query({ label: name, color })
    .accept('image/svg+xml')
    .timeout({ deadline: 5_000 });
  return response.text;
}
