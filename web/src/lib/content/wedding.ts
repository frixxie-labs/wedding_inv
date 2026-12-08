import { confirmed, tbc, type WeddingContent } from './types.ts';

/**
 * Wedding content. Placeholders are marked `provisional` or `tbc` and shown
 * as "to be confirmed" until replaced with real details.
 */
export const wedding: WeddingContent = {
	couple: confirmed('Viktoria & Fredrik'),
	letter: {
		en: 'Dear friends and family, we are getting married! We would love for you to join us for a weekend in Poland: a celebration on a rooftop in Kraków, followed by a relaxed day together in the Tatra mountains. Having you there would mean the world to us.',
		nb: 'Kjære venner og familie, vi skal gifte oss! Vi vil så gjerne at dere blir med oss på en helg i Polen: en feiring på en takterrasse i Kraków, etterfulgt av en rolig dag sammen i Tatrafjellene. Det ville bety alt for oss å ha dere der.',
		ru: 'Дорогие друзья и родные, мы женимся! Мы будем очень рады, если вы проведёте с нами выходные в Польше: праздник на крыше в Кракове, а затем спокойный день вместе в Татрах. Ваше присутствие очень много для нас значит.'
	},
	day1: {
		id: 'day1',
		date: confirmed('2027-06-11'),
		title: { en: 'The wedding day', nb: 'Bryllupsdagen', ru: 'День свадьбы' },
		description: {
			en: 'Reception, ceremony, dinner and party on the rooftop of Hotel Kossak in Kraków.',
			nb: 'Mottakelse, vielse, middag og fest på takterrassen på Hotel Kossak i Kraków.',
			ru: 'Приём, церемония, ужин и праздник на крыше отеля Kossak в Кракове.'
		},
		venue: confirmed({
			name: {
				en: 'Hotel Kossak, rooftop restaurant',
				nb: 'Hotel Kossak, takrestauranten',
				ru: 'Отель Kossak, ресторан на крыше'
			},
			address: confirmed('plac Kossaka 1, 31-106 Kraków, Poland'),
			mapUrl: confirmed(
				'https://www.google.com/maps/search/?api=1&query=Hotel+Kossak+Krak%C3%B3w'
			)
		}),
		timeline: [
			{
				time: confirmed('15:00'),
				title: { en: 'Reception', nb: 'Mottakelse', ru: 'Приём гостей' }
			},
			{ time: confirmed('16:00'), title: { en: 'Ceremony', nb: 'Vielse', ru: 'Церемония' } },
			{
				time: confirmed('17:30'),
				title: { en: 'Dinner and party', nb: 'Middag og fest', ru: 'Ужин и праздник' },
				description: {
					en: 'With an open bar. Until 2 am.',
					nb: 'Med åpen bar. Til kl. 02.',
					ru: 'С открытым баром. До 2 часов ночи.'
				}
			}
		]
	},
	day2: {
		id: 'day2',
		date: confirmed('2027-06-12'),
		title: {
			en: 'A day at the thermal baths',
			nb: 'En dag på termalbadet',
			ru: 'День в термальных бассейнах'
		},
		description: {
			en: 'A relaxed day trip to the Tatra mountains, centred on the thermal baths.',
			nb: 'En rolig dagstur til Tatrafjellene, med termalbadene som høydepunkt.',
			ru: 'Спокойная поездка в Татры, главное событие дня — термальные бассейны.'
		},
		venue: tbc,
		timeline: [],
		meetingPoint: confirmed({
			en: 'Hotel Kossak at 11:30.',
			nb: 'Hotel Kossak kl. 11.30.',
			ru: 'Отель Kossak в 11:30.'
		}),
		transport: confirmed({
			en: 'We have arranged a bus there and back, with a stop for lunch on the way.',
			nb: 'Vi har ordnet buss tur-retur, med stopp for lunsj underveis.',
			ru: 'Мы организовали автобус туда и обратно, с остановкой на обед по пути.'
		}),
		bring: confirmed({
			en: 'A towel, swimwear and flip-flops.',
			nb: 'Håndkle, badetøy og slippers.',
			ru: 'Полотенце, купальник и шлёпанцы.'
		}),
		costs: confirmed({
			en: 'We cover the bus and the baths. Lunch is at your own expense.',
			nb: 'Vi dekker buss og bad. Lunsj betaler dere selv.',
			ru: 'Автобус и бассейны мы оплачиваем. Обед оплачивается самостоятельно.'
		}),
		return: confirmed({
			en: 'Back at Hotel Kossak in the evening.',
			nb: 'Tilbake ved Hotel Kossak om kvelden.',
			ru: 'Возвращение к отелю Kossak вечером.'
		})
	},
	details: [
		{
			title: { en: 'Dress code', nb: 'Antrekk', ru: 'Дресс-код' },
			body: confirmed({
				en: 'Formal. Our wedding colours are blush pink and powder blue, but you are not required to wear them.',
				nb: 'Formelt. Bryllupsfargene våre er blush rosa og pudderblått, men dere trenger ikke å bruke dem.',
				ru: 'Торжественный. Цвета нашей свадьбы — пудрово-розовый и пудрово-голубой, но носить их не обязательно.'
			})
		},
		{
			title: { en: 'Accommodation', nb: 'Overnatting', ru: 'Проживание' },
			body: confirmed({
				en: 'We recommend staying at Hotel Kossak or nearby. Please note that guests book and pay for their own accommodation.',
				nb: 'Vi anbefaler å bo på Hotel Kossak eller i nærheten. Merk at gjestene selv bestiller og betaler for overnatting.',
				ru: 'Рекомендуем остановиться в отеле Kossak или поблизости. Обратите внимание: гости сами бронируют и оплачивают проживание.'
			})
		},
		{
			title: { en: 'Getting there', nb: 'Reise', ru: 'Как добраться' },
			body: confirmed({
				en: 'Fly to Kraków Airport (KRK). Download the Uber app, and order a taxi once you have picked up your luggage. The ride to the city centre costs about 15 USD.',
				nb: 'Fly til Kraków lufthavn (KRK). Last ned Uber-appen, og bestill taxi når du har hentet bagasjen. Turen til sentrum koster rundt 15 USD.',
				ru: 'Прилетайте в аэропорт Кракова (KRK). Скачайте приложение Uber и закажите такси, когда получите багаж. Поездка до центра стоит около 15 USD.'
			})
		},
		{
			title: { en: 'Gifts', nb: 'Gaver', ru: 'Подарки' },
			body: confirmed({
				en: 'Your presence is the greatest gift. If you still want to bring something, please make it something that fits in a suitcase. We are saving for our honeymoon ;)',
				nb: 'At dere kommer er den største gaven. Vil dere likevel ta med noe, må det gjerne være noe som får plass i kofferten. Vi sparer til bryllupsreisen ;)',
				ru: 'Ваше присутствие — лучший подарок. Если всё же захотите что-то подарить, пусть это поместится в чемодан. Мы копим на медовый месяц ;)'
			})
		}
	],
	closing: confirmed('Viktoria & Fredrik')
};
