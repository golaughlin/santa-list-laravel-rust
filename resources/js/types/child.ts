export type Gender = 'boy' | 'girl' | 'other';

export type Standing = 'nice' | 'naughty';

export interface Toy {
    id: number;
    name: string;
}

export interface Present {
    id: number;
    child_id: number;
    toy_id: number;
    notes: string | null;
}

export interface Child {
    id: number;
    first_name: string;
    last_name: string;
    date_of_birth: string;
    gender: Gender;
    street_address: string;
    city: string;
    region: string | null;
    postal_code: string | null;
    country: string;
    standing: Standing;
}

export const genderLabels: Record<Gender, string> = {
    boy: 'Boy',
    girl: 'Girl',
    other: 'Other',
};

export function fullName(child: Child): string {
    return `${child.first_name} ${child.last_name}`;
}

export function ageOf(child: Child): number {
    const [year, month, day] = child.date_of_birth.split('-').map(Number);
    const today = new Date();
    const hadBirthday = today.getMonth() + 1 > month || (today.getMonth() + 1 === month && today.getDate() >= day);

    return today.getFullYear() - year - (hadBirthday ? 0 : 1);
}

export function formatAddress(child: Child): string[] {
    const locality = [child.city, child.region, child.postal_code].filter(Boolean).join(', ');

    return [child.street_address, locality, child.country];
}
