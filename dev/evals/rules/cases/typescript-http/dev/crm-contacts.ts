import axios, { type AxiosInstance, isAxiosError } from 'axios';

export interface Contact {
  id: string;
  email: string;
}

export class Contacts {
  private readonly http: AxiosInstance;

  constructor(token: string) {
    this.http = axios.create({ //~
      baseURL: 'https://crm.example.com/api',
      headers: { authorization: `Bearer ${token}` },
    });
  }

  async byEmail(email: string): Promise<Contact | undefined> {
    try {
      const { data } = await this.http.get<Contact>('/contacts', { params: { email } }); //~
      return data;
    } catch (error) {
      if (isAxiosError(error) && error.response?.status === 404) return undefined;
      throw error;
    }
  }

  async remove(id: string): Promise<void> {
    await this.http.delete(`/contacts/${id}`); //~
  }
}

export const ping = () => axios('https://crm.example.com/ping'); //~
