import { HttpClient, HttpParams } from '@angular/common/http';
import { Injectable, inject } from '@angular/core';
import { type Observable, map } from 'rxjs';

export interface Patient {
  id: string;
  name: string;
}

@Injectable({ providedIn: 'root' })
export class PatientService {
  private readonly http = inject(HttpClient); //?
  private readonly open = new Map<string, Patient>();

  search(name: string): Observable<Patient[]> {
    const params = new HttpParams().set('name', name);
    return this.http.get<{ items: Patient[] }>('/api/patients', { params }).pipe(map((page) => page.items)); //~
  }

  save(patient: Patient): Observable<Patient> {
    this.open.delete(patient.id);
    return this.http.put<Patient>(`/api/patients/${patient.id}`, patient); //~
  }

  opened(id: string): Patient | undefined {
    return this.open.get(id);
  }
}
