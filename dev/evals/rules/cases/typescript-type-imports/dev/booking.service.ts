import { Injectable, Logger } from '@nestjs/common';
import { InjectRepository } from '@nestjs/typeorm';
import { Repository } from 'typeorm'; //?
import { Booking } from './booking.entity';
import { MailService } from '../mail/mail.service'; //?
import { CreateBookingDto } from './create-booking.dto'; //~

@Injectable()
export class BookingService {
  private readonly logger = new Logger(BookingService.name);

  constructor(
    @InjectRepository(Booking) private readonly bookings: Repository<Booking>,
    private readonly mail: MailService,
  ) {}

  async create(input: CreateBookingDto): Promise<Booking> {
    const booking = await this.bookings.save(this.bookings.create(input));
    this.logger.log(`Booked room ${booking.room}`);
    await this.mail.confirm(booking);
    return booking;
  }
}
