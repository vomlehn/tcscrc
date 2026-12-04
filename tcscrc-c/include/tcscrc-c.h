/**
 * @file tcscrc-c.h
 * @brief tcscrc for C and C++: every CRC of the reveng catalogue by name
 *        or alias, and any other by its parameters, of any width from 1 to
 *        128 bits.
 *
 * One header for both languages: the C interface, under `extern "C"` for
 * C++, and after it, for C++ alone, a class that frees its CRC itself.
 * Link with `libtcscrc-c` (`pkg-config --libs tcscrc-c`).
 *
 * A 128-bit value is a ::tcscrc_u128, two 64-bit halves. A function that
 * can fail returns a ::tcscrc_status and gives its value through a
 * pointer; ::tcscrc_status_message says what a status means.
 *
 * Threads: every function may be called from any number of threads at
 * once. A ::tcscrc_crc never changes once made, so any number of threads
 * may compute with one at once; a ::tcscrc_digest changes with each
 * update, so one thread uses it at a time.
 *
 * Allocation: tcscrc_crc_new() allocates a CRC's table, 4 KiB, and
 * tcscrc_crc_free() frees it, so a program makes its CRCs as it starts.
 * Nothing else allocates.
 *
 * It is written by hand, and tcscrc-c/tests/c_and_cpp.rs holds it to the
 * library by compiling a program against it as C and as C++ and running
 * both.
 */

#ifndef TCSCRC_C_H
#define TCSCRC_C_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** A value of up to 128 bits, as two halves. */
typedef struct tcscrc_u128 {
	/** The more significant 64 bits. */
	uint64_t hi;
	/** The less significant 64 bits. */
	uint64_t lo;
} tcscrc_u128;

/** What a call did. */
typedef enum tcscrc_status {
	/** It did what was asked. */
	TCSCRC_OK = 0,
	/** A pointer that must point at something was null. */
	TCSCRC_NULL = 1,
	/** A width was 0 or more than 128. */
	TCSCRC_BAD_WIDTH = 2,
	/** A polynomial was even, or did not fit its width. */
	TCSCRC_BAD_POLY = 3,
	/** An initial value did not fit its width. */
	TCSCRC_BAD_INIT = 4,
	/** A final XOR did not fit its width. */
	TCSCRC_BAD_XOROUT = 5,
	/** More than 16 bytes were asked to hold a value. */
	TCSCRC_TOO_LONG = 6
} tcscrc_status;

/** How well the catalogue knows an algorithm is right, strongest first. */
typedef enum tcscrc_class {
	/** A standard or its system's code gives it, and sources agree. */
	TCSCRC_CLASS_ATTESTED = 0,
	/** Codewords from a real system confirm it. */
	TCSCRC_CLASS_CONFIRMED = 1,
	/** A standard or paper gives it, with nothing to confirm it. */
	TCSCRC_CLASS_ACADEMIC = 2,
	/** Known only from a third party's account. */
	TCSCRC_CLASS_THIRD_PARTY = 3
} tcscrc_class;

/** Which byte of a value goes first. */
typedef enum tcscrc_order {
	/** The most significant byte first. */
	TCSCRC_BIG = 0,
	/** The least significant byte first. */
	TCSCRC_LITTLE = 1
} tcscrc_order;

/** How a simple checksum combines the bytes. */
typedef enum tcscrc_combine {
	/** Adds them, keeping the low bits of the sum. */
	TCSCRC_SUM = 0,
	/** Combines them by exclusive or. */
	TCSCRC_XOR = 1
} tcscrc_combine;

/** The parameters of a CRC, in the Rocksoft model. */
typedef struct tcscrc_params {
	/** The width in bits, 1 to 128. */
	uint8_t width;
	/** Whether bytes go in least significant bit first. */
	bool refin;
	/** Whether the register is reflected before the final XOR. */
	bool refout;
	/** The polynomial, without its highest term. */
	tcscrc_u128 poly;
	/** The register before the first byte. */
	tcscrc_u128 init;
	/** What the result is combined with by exclusive or. */
	tcscrc_u128 xorout;
} tcscrc_params;

/** An algorithm of the catalogue; the library keeps it. */
typedef struct tcscrc_algorithm tcscrc_algorithm;

/** A simple checksum, the sum or the XOR of the bytes; the library keeps it. */
typedef struct tcscrc_simple tcscrc_simple;

/** A CRC ready to compute, made by tcscrc_crc_new(). */
typedef struct tcscrc_crc tcscrc_crc;

/** A CRC running over bytes that arrive in pieces, kept by the caller. */
typedef struct tcscrc_digest {
	/** The CRC it computes, which outlives it. */
	const tcscrc_crc *crc;
	/** Its state, which means nothing outside the library. */
	tcscrc_u128 state;
} tcscrc_digest;

/**
 * How many algorithms the catalogue has.
 *
 * @return The number.
 */
size_t tcscrc_catalogue_len(void);

/**
 * An algorithm of the catalogue, by its place.
 *
 * @param index Its place, from 0.
 * @return The algorithm, or NULL past the last.
 */
const tcscrc_algorithm *tcscrc_catalogue_at(size_t index);

/**
 * Finds an algorithm by its name or an alias, in any case, with or
 * without its punctuation: "CRC-16/IBM-3740", "crc16_ibm_3740" and
 * "CRC-16/CCITT-FALSE" are one algorithm.
 *
 * @param name The name.
 * @return The algorithm, or NULL where there is none of that name.
 */
const tcscrc_algorithm *tcscrc_find(const char *name);

/**
 * An algorithm's name in the catalogue.
 *
 * @param algorithm The algorithm.
 * @return The name, which the library keeps; NULL for NULL.
 */
const char *tcscrc_algorithm_name(const tcscrc_algorithm *algorithm);

/**
 * How many aliases an algorithm has.
 *
 * @param algorithm The algorithm.
 * @return The number; 0 for NULL.
 */
size_t tcscrc_algorithm_alias_count(const tcscrc_algorithm *algorithm);

/**
 * One of an algorithm's aliases.
 *
 * @param algorithm The algorithm.
 * @param index     Which alias, from 0.
 * @return The alias, which the library keeps; NULL past the last.
 */
const char *tcscrc_algorithm_alias(const tcscrc_algorithm *algorithm,
				   size_t index);

/**
 * How well the catalogue knows an algorithm is right.
 *
 * @param algorithm The algorithm.
 * @return Its class; the weakest, TCSCRC_CLASS_THIRD_PARTY, for NULL.
 */
tcscrc_class tcscrc_algorithm_class(const tcscrc_algorithm *algorithm);

/**
 * An algorithm's parameters, check value and residue. Any of the three
 * places may be NULL, and that one is not given.
 *
 * @param algorithm The algorithm.
 * @param params    Where its parameters go.
 * @param check     Where its CRC of "123456789" goes.
 * @param residue   Where its residue goes.
 * @return TCSCRC_OK, or TCSCRC_NULL for a NULL algorithm.
 */
tcscrc_status tcscrc_algorithm_params(const tcscrc_algorithm *algorithm,
				      tcscrc_params *params,
				      tcscrc_u128 *check,
				      tcscrc_u128 *residue);

/**
 * Says what a status means.
 *
 * @param status The status.
 * @return Words the library keeps.
 */
const char *tcscrc_status_message(tcscrc_status status);

/**
 * Checks parameters a caller states.
 *
 * @param params The parameters.
 * @return TCSCRC_OK, or what is wrong with them.
 */
tcscrc_status tcscrc_params_check(const tcscrc_params *params);

/**
 * Makes a CRC ready to compute, allocating its table.
 *
 * @param params Its parameters.
 * @param out    Where the CRC goes; NULL on failure.
 * @return TCSCRC_OK, or what is wrong.
 */
tcscrc_status tcscrc_crc_new(const tcscrc_params *params,
			     tcscrc_crc **out);

/**
 * Frees a CRC tcscrc_crc_new() made. NULL does nothing.
 *
 * @param crc The CRC, not used again.
 */
void tcscrc_crc_free(tcscrc_crc *crc);

/**
 * How many bytes a CRC takes when written whole.
 *
 * @param crc The CRC.
 * @return Its width rounded up to whole bytes; 0 for NULL.
 */
size_t tcscrc_crc_bytes(const tcscrc_crc *crc);

/**
 * The CRC of some bytes.
 *
 * @param crc  The CRC.
 * @param data The bytes; may be NULL where len is 0.
 * @param len  How many.
 * @param out  Where the CRC goes.
 * @return TCSCRC_OK, or TCSCRC_NULL.
 */
tcscrc_status tcscrc_checksum(const tcscrc_crc *crc, const uint8_t *data,
			      size_t len, tcscrc_u128 *out);

/**
 * Begins a CRC of bytes that arrive in pieces.
 *
 * @param crc    The CRC, which must outlive the digest.
 * @param digest The digest, begun.
 * @return TCSCRC_OK, or TCSCRC_NULL.
 */
tcscrc_status tcscrc_digest_begin(const tcscrc_crc *crc,
				  tcscrc_digest *digest);

/**
 * Runs more bytes through a digest.
 *
 * @param digest The digest.
 * @param data   The bytes; may be NULL where len is 0.
 * @param len    How many.
 * @return TCSCRC_OK, or TCSCRC_NULL.
 */
tcscrc_status tcscrc_digest_update(tcscrc_digest *digest,
				   const uint8_t *data, size_t len);

/**
 * The CRC of every byte a digest has had; the digest may go on after.
 *
 * @param digest The digest.
 * @param out    Where the CRC goes.
 * @return TCSCRC_OK, or TCSCRC_NULL.
 */
tcscrc_status tcscrc_digest_finish(const tcscrc_digest *digest,
				   tcscrc_u128 *out);

/**
 * Writes a value as some number of bytes.
 *
 * @param value The value; bits beyond len bytes are dropped.
 * @param order Which byte goes first.
 * @param out   Where it goes.
 * @param len   How many bytes, at most 16.
 * @return TCSCRC_OK, TCSCRC_NULL or TCSCRC_TOO_LONG.
 */
tcscrc_status tcscrc_put(tcscrc_u128 value, tcscrc_order order,
			 uint8_t *out, size_t len);

/**
 * Reads a value written as some number of bytes.
 *
 * @param order Which byte went first.
 * @param data  The bytes.
 * @param len   How many, at most 16.
 * @param out   Where the value goes.
 * @return TCSCRC_OK, TCSCRC_NULL or TCSCRC_TOO_LONG.
 */
tcscrc_status tcscrc_get(tcscrc_order order, const uint8_t *data,
			 size_t len, tcscrc_u128 *out);

/**
 * How many simple checksums there are: SUM-8, SUM-16, SUM-32 and XOR-8.
 *
 * @return The number.
 */
size_t tcscrc_simple_len(void);

/**
 * A simple checksum, by its place.
 *
 * @param index Its place, from 0.
 * @return The checksum, or NULL past the last.
 */
const tcscrc_simple *tcscrc_simple_at(size_t index);

/**
 * Finds a simple checksum by its name, in any case, with or without its
 * punctuation: "SUM-8", "sum8".
 *
 * @param name The name.
 * @return The checksum, or NULL where there is none of that name.
 */
const tcscrc_simple *tcscrc_find_simple(const char *name);

/**
 * A simple checksum's name.
 *
 * @param simple The checksum.
 * @return The name, which the library keeps; NULL for NULL.
 */
const char *tcscrc_simple_name(const tcscrc_simple *simple);

/**
 * How a simple checksum combines the bytes.
 *
 * @param simple The checksum.
 * @return TCSCRC_SUM or TCSCRC_XOR; TCSCRC_SUM for NULL.
 */
tcscrc_combine tcscrc_simple_combine(const tcscrc_simple *simple);

/**
 * How many bits a simple checksum keeps.
 *
 * @param simple The checksum.
 * @return 8, 16 or 32; 0 for NULL.
 */
uint8_t tcscrc_simple_width(const tcscrc_simple *simple);

/**
 * Goes on computing a simple checksum of bytes that arrive in pieces, or
 * computes it of the first: give 0 as so_far for the first piece.
 *
 * @param simple The checksum.
 * @param so_far The checksum of the pieces before.
 * @param data   The next piece; may be NULL where len is 0.
 * @param len    How many bytes.
 * @param out    Where the checksum of every piece so far goes.
 * @return TCSCRC_OK, or TCSCRC_NULL.
 */
tcscrc_status tcscrc_simple_update(const tcscrc_simple *simple,
				   tcscrc_u128 so_far, const uint8_t *data,
				   size_t len, tcscrc_u128 *out);

#ifdef __cplusplus
} /* extern "C" */

namespace tcscrc {

/**
 * A CRC ready to compute, freed when it goes. Move-only.
 *
 * Made as a program starts, since making one allocates. Check ok() after
 * making one: a CRC whose parameters were refused computes nothing, and
 * status() says why.
 */
class Crc {
public:
	/**
	 * Makes a CRC from its parameters.
	 *
	 * @param params Its parameters.
	 */
	explicit Crc(const tcscrc_params &params)
	{
		status_ = tcscrc_crc_new(&params, &crc_);
	}

	/**
	 * Makes a CRC of the catalogue's, by its name or an alias.
	 *
	 * @param name The name.
	 */
	explicit Crc(const char *name)
	{
		tcscrc_params params;
		status_ = tcscrc_algorithm_params(tcscrc_find(name), &params,
						  nullptr, nullptr);
		if (status_ == TCSCRC_OK)
			status_ = tcscrc_crc_new(&params, &crc_);
	}

	/** Frees the CRC. */
	~Crc() { tcscrc_crc_free(crc_); }

	Crc(const Crc &) = delete;
	Crc &operator=(const Crc &) = delete;

	/**
	 * Takes another's CRC, leaving it with none.
	 *
	 * @param other The other.
	 */
	Crc(Crc &&other) noexcept : crc_(other.crc_), status_(other.status_)
	{
		other.crc_ = nullptr;
		other.status_ = TCSCRC_NULL;
	}

	/**
	 * Takes another's CRC, freeing this one's.
	 *
	 * @param other The other.
	 * @return This.
	 */
	Crc &operator=(Crc &&other) noexcept
	{
		if (this != &other) {
			tcscrc_crc_free(crc_);
			crc_ = other.crc_;
			status_ = other.status_;
			other.crc_ = nullptr;
			other.status_ = TCSCRC_NULL;
		}
		return *this;
	}

	/**
	 * Whether it was made.
	 *
	 * @return True if it computes.
	 */
	bool ok() const { return crc_ != nullptr; }

	/**
	 * Why it was not made, or TCSCRC_OK.
	 *
	 * @return The status.
	 */
	tcscrc_status status() const { return status_; }

	/**
	 * The CRC of some bytes.
	 *
	 * @param data The bytes.
	 * @param len  How many.
	 * @param out  Where the CRC goes.
	 * @return TCSCRC_OK, or TCSCRC_NULL where it was not made.
	 */
	tcscrc_status checksum(const void *data, size_t len,
			       tcscrc_u128 &out) const
	{
		return tcscrc_checksum(crc_, static_cast<const uint8_t *>(data),
				       len, &out);
	}

	/**
	 * Begins a CRC of bytes that arrive in pieces.
	 *
	 * @param digest The digest, begun.
	 * @return TCSCRC_OK, or TCSCRC_NULL where it was not made.
	 */
	tcscrc_status begin(tcscrc_digest &digest) const
	{
		return tcscrc_digest_begin(crc_, &digest);
	}

	/**
	 * How many bytes the CRC takes when written whole.
	 *
	 * @return The number; 0 where it was not made.
	 */
	size_t bytes() const { return tcscrc_crc_bytes(crc_); }

private:
	/** The CRC, or null where it was not made. */
	tcscrc_crc *crc_ = nullptr;
	/** Why it was not made, or TCSCRC_OK. */
	tcscrc_status status_ = TCSCRC_NULL;
};

/**
 * A simple checksum, the sum or the XOR of the bytes. The library keeps
 * them, so this holds only a pointer, and may be copied freely. Check ok()
 * after making one by name.
 */
class Simple {
public:
	/**
	 * Finds a simple checksum by its name.
	 *
	 * @param name The name, such as "SUM-8" or "xor8".
	 */
	explicit Simple(const char *name) : simple_(tcscrc_find_simple(name))
	{
	}

	/**
	 * Whether one of that name was found.
	 *
	 * @return True if it computes.
	 */
	bool ok() const { return simple_ != nullptr; }

	/**
	 * Its name.
	 *
	 * @return The name; NULL where none was found.
	 */
	const char *name() const { return tcscrc_simple_name(simple_); }

	/**
	 * How many bits it keeps.
	 *
	 * @return 8, 16 or 32; 0 where none was found.
	 */
	uint8_t width() const { return tcscrc_simple_width(simple_); }

	/**
	 * How it combines the bytes.
	 *
	 * @return TCSCRC_SUM or TCSCRC_XOR.
	 */
	tcscrc_combine combine() const
	{
		return tcscrc_simple_combine(simple_);
	}

	/**
	 * The checksum of some bytes.
	 *
	 * @param data The bytes.
	 * @param len  How many.
	 * @param out  Where the checksum goes.
	 * @return TCSCRC_OK, or TCSCRC_NULL where none was found.
	 */
	tcscrc_status checksum(const void *data, size_t len,
			       tcscrc_u128 &out) const
	{
		tcscrc_u128 zero = {0, 0};
		return update(zero, data, len, out);
	}

	/**
	 * Goes on computing the checksum of bytes that arrive in pieces.
	 *
	 * @param so_far The checksum of the pieces before; 0 for the first.
	 * @param data   The next piece.
	 * @param len    How many bytes.
	 * @param out    Where the checksum of every piece so far goes.
	 * @return TCSCRC_OK, or TCSCRC_NULL where none was found.
	 */
	tcscrc_status update(tcscrc_u128 so_far, const void *data, size_t len,
			     tcscrc_u128 &out) const
	{
		return tcscrc_simple_update(
			simple_, so_far, static_cast<const uint8_t *>(data),
			len, &out);
	}

private:
	/** The checksum, or null where none of the name was found. */
	const tcscrc_simple *simple_;
};

} /* namespace tcscrc */

#endif /* __cplusplus */

#endif /* TCSCRC_C_H */
