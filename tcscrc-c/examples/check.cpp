/*
 * examples/check.c's checks through the C++ class, which frees its CRC
 * itself: the two must print the same lines. See tests/c_and_cpp.rs.
 */

#include <cinttypes>
#include <cstdio>
#include <cstring>
#include <utility>

#include "tcscrc-c.h"

/**
 * Prints a value as hexadecimal.
 *
 * @param what  What it is.
 * @param value The value.
 */
static void show(const char *what, tcscrc_u128 value)
{
	std::printf("%s 0x%016" PRIx64 "%016" PRIx64 "\n", what, value.hi,
		    value.lo);
}

/**
 * Runs the checks.
 *
 * @return 0, or 1 where a call failed.
 */
int main()
{
	const char *nine = "123456789";
	const tcscrc_algorithm *found = tcscrc_find("crc-16/ccitt");
	tcscrc_u128 check, got;
	tcscrc_digest digest;
	uint8_t bytes[3];

	std::printf("catalogue %zu\n", tcscrc_catalogue_len());
	if (!found)
		return 1;
	std::printf("found %s, alias 0 %s, of %zu\n",
		    tcscrc_algorithm_name(found),
		    tcscrc_algorithm_alias(found, 0),
		    tcscrc_algorithm_alias_count(found));
	if (tcscrc_algorithm_params(found, nullptr, &check, nullptr))
		return 1;
	show("check", check);
	{
		// Made by name, and moved, which leaves the first with none.
		tcscrc::Crc first("crc-16/ccitt");
		tcscrc::Crc crc(std::move(first));
		if (first.ok() || !crc.ok() || crc.checksum(nine, 9, got))
			return 1;
		show("whole", got);
		const uint8_t *octets =
			reinterpret_cast<const uint8_t *>(nine);
		if (crc.begin(digest) ||
		    tcscrc_digest_update(&digest, octets, 4) ||
		    tcscrc_digest_update(&digest, octets + 4, 5) ||
		    tcscrc_digest_finish(&digest, &got))
			return 1;
		show("pieces", got);
		std::printf("bytes %zu\n", crc.bytes());
	}

	tcscrc_params params;
	std::memset(&params, 0, sizeof params);
	params.width = 82;
	params.refin = params.refout = true;
	params.poly.hi = 0x308c;
	params.poly.lo = 0x111011401440411ULL;
	{
		tcscrc::Crc darc(params);
		if (!darc.ok() || darc.checksum(nine, 9, got))
			return 1;
		show("darc", got);
	}
	params.poly.lo &= ~static_cast<uint64_t>(1);
	tcscrc::Crc even(params);
	std::printf("even %s\n", tcscrc_status_message(even.status()));

	got.hi = 0;
	got.lo = 0x123456;
	if (tcscrc_put(got, TCSCRC_BIG, bytes, 3))
		return 1;
	std::printf("big %02x %02x %02x\n", bytes[0], bytes[1], bytes[2]);
	if (tcscrc_put(got, TCSCRC_LITTLE, bytes, 3))
		return 1;
	std::printf("little %02x %02x %02x\n", bytes[0], bytes[1], bytes[2]);
	std::printf("unknown %s\n",
		    tcscrc_find("CRC-99/NOTHING") ? "found" : "none");

	// The simple checksums, through the class.
	{
		tcscrc::Simple sum("sum16");
		if (!sum.ok())
			return 1;
		std::printf("simple %zu, %s, %u bits, %s\n",
			    tcscrc_simple_len(), sum.name(),
			    static_cast<unsigned>(sum.width()),
			    sum.combine() == TCSCRC_XOR ? "xor" : "sum");
		tcscrc_u128 zero = {0, 0};
		if (sum.update(zero, nine, 4, got) ||
		    sum.update(got, nine + 4, 5, got))
			return 1;
		show("sum", got);
		if (tcscrc::Simple("XOR-8").checksum(nine, 9, got))
			return 1;
		show("xor", got);
	}
	return 0;
}
